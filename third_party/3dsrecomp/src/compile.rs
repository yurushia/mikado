//! compiling the generated C, a compiler per core as long as the memory
//! holds them, into a shared library a host loads or a static one a program
//! links in.

use std::collections::{hash_map::DefaultHasher, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Condvar, Mutex};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// floating point has to round exactly the way the interpreter does, so
/// nothing may be fused into a multiply-add.
const FLAGS: &[&str] = &["-O2", "-ffp-contract=off", "-fno-math-errno", "-w"];
/// what only matters for ELF and Mach-O, and that compilers for Windows
/// refuse or ignore.
const UNIX_FLAGS: &[&str] = &["-fPIC", "-fvisibility=hidden"];

/// gcc collects its garbage far less often on a machine with a lot of
/// memory, and with that a file of generated code took 7.8 GB at its peak
/// instead of 4.8.
const GCC_FLAGS: &[&str] = &["--param", "ggc-min-expand=20", "--param", "ggc-min-heapsize=65536"];

/// about how many bytes a compiler takes at its peak for each byte of
/// generated C it compiles, gcc 16 keeping a whole file of functions in
/// memory took around 450 for one of 2.9 MB.
#[allow(dead_code)] // upstream's estimate, now inside plan()
const MEMORY_PER_BYTE: u64 = 600;

/// what to leave of the memory there is for everything else.
const RESERVE: u64 = 1 << 30;

/// Mikado patch (Android). A compiler's memory follows the largest single
/// function in a file, not the file: measured with clang 18 on Windows, two
/// files of 2.2 MB peaked at 1.4 and 0.5 GB, their largest functions being 2.1
/// and 1.1 MB. On a Thor, clang 21 passed 4.8 GB mapped on one such file within
/// 5 seconds (Shin Megami Tensei IV: Apocalypse has a function of 12,500
/// instructions) and the app was killed for memory. A function can't be split
/// over files, so a file with a function this large (bytes of C) is compiled
/// with -O0 instead, where the same file took 6 s and half the memory against
/// 219 s at -O2 and, past it, other files are budgeted by their largest function.
const GIANT_FUNCTION: u64 = 1_000_000;
/// bytes of memory for each byte of a file's largest function at -O2 and at
/// -O0, and for each byte of the whole file (many small functions): about 4 times
/// the clang 18 figures measured on Windows (650, 320 and 225), because clang 21
/// on Android came out several times higher on the same kind of file.
const ANDROID_PER_FUNCTION_O2: u64 = 3000;
const ANDROID_PER_FUNCTION_O0: u64 = 1400;
const ANDROID_PER_FILE: u64 = 1400;

/// the bytes of the largest function in generated C: a function starts at a
/// line that begins at its first column and ends in "(Context *ctx) {".
fn largest_function(text: &[u8]) -> u64 {
    const END: &[u8] = b"(Context *ctx) {";
    let mut starts: Vec<usize> = Vec::new();
    let mut line = 0;
    while line < text.len() {
        let end = text[line..].iter().position(|&b| b == b'\n').map_or(text.len(), |n| line + n);
        let first = text[line];
        if first != b' ' && first != b'#' && first != b'}' && first != b'/' && first != b'\n' && text[line..end].ends_with(END) {
            starts.push(line);
        }
        line = end + 1;
    }
    starts.push(text.len());
    starts.windows(2).map(|pair| (pair[1] - pair[0]) as u64).max().unwrap_or(0)
}

/// what compiling a file takes, in bytes of memory, and whether it is
/// compiled without optimization, for a file of file_bytes whose largest
/// function is largest bytes of C. off Android: the file's size only, as upstream.
fn plan(file_bytes: u64, largest: u64, android: bool) -> (u64, bool) {
    if !android {
        return (file_bytes * 600, false);
    }
    if largest >= GIANT_FUNCTION {
        return ((largest * ANDROID_PER_FUNCTION_O0).max(file_bytes * ANDROID_PER_FILE), true);
    }
    ((largest * ANDROID_PER_FUNCTION_O2).max(file_bytes * ANDROID_PER_FILE), false)
}

/// what progress hears after each file, how many are done and of how
/// many, answering whether to go on.
pub type Progress<'a> = &'a (dyn Fn(usize, usize) -> bool + Sync);

/// a C compiler: a program, and the arguments that go before the rest,
/// none for gcc, cc for zig, whose compiler is zig cc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiler {
    pub program: PathBuf,
    pub leading: Vec<String>,
}

impl Compiler {
    pub fn new(program: impl Into<PathBuf>, leading: &[&str]) -> Compiler {
        Compiler { program: program.into(), leading: leading.iter().map(|arg| arg.to_string()).collect() }
    }

    /// the compiler CC names, or else the first of the usual ones that runs.
    /// on Windows MinGW's gcc comes first, it links a DLL with nothing else
    /// installed.
    pub fn find() -> Option<Compiler> {
        if let Some(named) = std::env::var("CC").ok().filter(|named| !named.trim().is_empty()) {
            return Some(Compiler::named(&named));
        }
        let compilers: &[&str] = if cfg!(windows) { &["gcc", "clang", "cc"] } else { &["cc", "gcc", "clang"] };
        compilers.iter().map(|name| Compiler::new(name, &[])).find(Compiler::runs)
    }

    /// what CC holds: a program, or a program and the arguments that go
    /// first, separated by spaces, like zig cc.
    fn named(value: &str) -> Compiler {
        if Path::new(value).exists() {
            return Compiler::new(value, &[]);
        }
        let mut words = value.split_whitespace();
        let program = words.next().unwrap_or(value);
        Compiler { program: program.into(), leading: words.map(str::to_owned).collect() }
    }

    /// whether it runs, asked for its version.
    pub fn runs(&self) -> bool {
        self.command().arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
    }

    /// a command that runs it, its leading arguments given.
    fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.leading);
        command
    }

    /// whether it is gcc, whose options for its garbage the others refuse.
    fn is_gcc(&self) -> bool {
        let output = self.command().arg("--version").output();
        output.is_ok_and(|output| String::from_utf8_lossy(&output.stdout).contains("Free Software Foundation"))
    }

    /// how it is called, for messages.
    pub fn describe(&self) -> String {
        std::iter::once(self.program.display().to_string()).chain(self.leading.iter().cloned()).collect::<Vec<_>>().join(" ")
    }
}

/// makes command run below normal priority, so that a game being played
/// keeps the processor while it compiles.
#[cfg(unix)]
fn lower(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: setpriority is safe to call between fork and exec
    unsafe {
        command.pre_exec(|| {
            libc::setpriority(libc::PRIO_PROCESS, 0, 10);
            Ok(())
        });
    }
}

#[cfg(windows)]
fn lower(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    command.creation_flags(BELOW_NORMAL_PRIORITY_CLASS);
}

#[cfg(not(any(unix, windows)))]
fn lower(_: &mut Command) {}

/// the memory the system has to spare, MemAvailable on Linux and the free
/// physical memory on Windows, or none when it can't tell.
fn spare_memory() -> Option<u64> {
    // Mikado patch: Android too (its target_os is "android"), which had no budget at all and ran a compiler on
    // every core at once until the low-memory killer ended the app
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let info = std::fs::read_to_string("/proc/meminfo").ok()?;
        let line = info.lines().find(|line| line.starts_with("MemAvailable:"))?;
        let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
        Some(kib * 1024)
    }
    #[cfg(windows)]
    {
        #[repr(C)]
        struct MemoryStatus {
            length: u32,
            load: u32,
            total_physical: u64,
            available_physical: u64,
            total_page_file: u64,
            available_page_file: u64,
            total_virtual: u64,
            available_virtual: u64,
            available_extended_virtual: u64,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
        }
        // SAFETY: the struct is MEMORYSTATUSEX, with its length filled in
        unsafe {
            let mut status: MemoryStatus = std::mem::zeroed();
            status.length = std::mem::size_of::<MemoryStatus>() as u32;
            (GlobalMemoryStatusEx(&mut status) != 0).then_some(status.available_physical)
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    None
}

/// the compiler to build with, the one given or else the one find() picks,
/// when it runs.
pub fn check(given: Option<&Compiler>) -> Result<Compiler, String> {
    let compiler = given.cloned().or_else(Compiler::find);
    if let Some(compiler) = compiler.as_ref().filter(|compiler| compiler.runs()) {
        return Ok(compiler.clone());
    }
    let name = compiler.map(|compiler| compiler.describe()).unwrap_or_else(|| if cfg!(windows) { "gcc" } else { "cc" }.to_owned());
    let suggestion = if cfg!(windows) {
        "install MinGW-w64's gcc, from MSYS2 or WinLibs, or LLVM's clang"
    } else {
        "install one such as gcc or clang"
    };
    Err(format!("there is no C compiler ({name}), {suggestion}, or name it in CC"))
}

/// Mikado patch: a folder of compiled objects kept between builds, each under a key made of the C it came from, the
/// flags and the compiler. A build killed for memory goes on from the files it had finished, and a build after a change
/// to a few files (an override, a patch, a mod) compiles only those. The objects of the files not in the latest build
/// are removed when it ends, so the folder is the size of one build's objects.
#[derive(Clone, Debug)]
pub struct ObjectCache {
    pub dir: PathBuf,
}

/// a key that is the same for the same C, flags and compiler and different for any change of them: 128 bits from two
/// hashes of everything, so that two files of 200 here never share one
pub fn cache_key(identity: &str, flags: &[&str], source: &[u8]) -> String {
    let mut hashes = [DefaultHasher::new(), DefaultHasher::new()];
    for (salt, hash) in hashes.iter_mut().enumerate() {
        (salt as u8).hash(hash);
        identity.hash(hash);
        flags.hash(hash);
        source.len().hash(hash);
        source.hash(hash);
    }
    format!("{:016x}{:016x}", hashes[0].finish(), hashes[1].finish())
}

/// what makes the compiler's output differ besides the flags: its version text and size, and the arguments it is
/// always given, less the paths among them (an app moves between installs, its files do not change)
fn compiler_identity(compiler: &Compiler) -> String {
    let version = compiler
        .command()
        .arg("--version")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default();
    let size = std::fs::metadata(&compiler.program).map_or(0, |meta| meta.len());
    let leading: Vec<&str> = compiler
        .leading
        .iter()
        .map(String::as_str)
        .filter(|arg| !(arg.starts_with("--sysroot") || arg.starts_with("-resource-dir") || arg.starts_with("--ld-path")))
        .collect();
    format!("{}|{size}|{}", version.trim(), leading.join(" "))
}

fn cached(cache: &ObjectCache, key: &str) -> PathBuf {
    cache.dir.join(format!("{key}.o"))
}

/// puts the cached object for key where the build wants it, true when there was one. always a copy, never a link: a
/// file that shares its storage with the cache would change the cache when anything wrote to it
fn restore(cache: &ObjectCache, key: &str, object: &Path) -> bool {
    let from = cached(cache, key);
    if !std::fs::metadata(&from).is_ok_and(|meta| meta.len() > 0) {
        return false;
    }
    let _ = std::fs::remove_file(object);
    std::fs::copy(&from, object).is_ok_and(|bytes| bytes > 0)
}

/// keeps a compiled object under key, written beside it first and renamed so that a build killed in the middle of
/// it never leaves half an object that looks whole
fn store(cache: &ObjectCache, key: &str, object: &Path) {
    let _ = std::fs::create_dir_all(&cache.dir);
    let temporary = cache.dir.join(format!("{key}.tmp{}", std::process::id()));
    if std::fs::copy(object, &temporary).is_ok() && std::fs::rename(&temporary, cached(cache, key)).is_ok() {
        return;
    }
    let _ = std::fs::remove_file(&temporary);
}

/// removes everything in the cache that is not an object of keys, half-written ones too
pub fn prune_cache(cache: &ObjectCache, keep: &HashSet<String>) -> usize {
    let mut removed = 0;
    if let Ok(entries) = std::fs::read_dir(&cache.dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let keep_it = name.strip_suffix(".o").is_some_and(|key| keep.contains(key));
            if !keep_it && std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

/// compiles sources, file names inside dir, and links them into library,
/// telling progress how many of them are done after each one. in the
/// background the compilers run below normal priority and leave a core.
pub fn compile(
    compiler: &Compiler,
    dir: &Path,
    sources: &[String],
    library: &Path,
    progress: Progress,
    background: bool,
) -> Result<(), String> {
    compile_with(compiler, dir, sources, library, progress, background, None)
}

/// compile, with objects kept in cache and taken from it when the C, flags and compiler are the same.
pub fn compile_with(
    compiler: &Compiler,
    dir: &Path,
    sources: &[String],
    library: &Path,
    progress: Progress,
    background: bool,
    cache: Option<&ObjectCache>,
) -> Result<(), String> {
    shared(compiler, &objects_with(compiler, dir, sources, progress, background, cache)?, library)
}

/// compiles sources, file names inside dir, each into an object beside it,
/// stopping when progress says so. a compiler starts once the memory there
/// is to spare holds what it is likely to take, and there is always one
/// running, so a machine with little memory builds slower instead of
/// running out of it.
pub fn objects(
    compiler: &Compiler,
    dir: &Path,
    sources: &[String],
    progress: Progress,
    background: bool,
) -> Result<Vec<PathBuf>, String> {
    objects_with(compiler, dir, sources, progress, background, None)
}

/// objects, with the compiled ones kept in cache (see ObjectCache).
pub fn objects_with(
    compiler: &Compiler,
    dir: &Path,
    sources: &[String],
    progress: Progress,
    background: bool,
    cache: Option<&ObjectCache>,
) -> Result<Vec<PathBuf>, String> {
    let gcc = compiler.is_gcc();
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let jobs = if background { cores.saturating_sub(1).max(1) } else { cores };
    let budget = spare_memory().map(|spare| spare.saturating_sub(RESERVE));
    let identity = cache.map(|_| compiler_identity(compiler));
    let mut keys: Vec<Option<String>> = Vec::with_capacity(sources.len());
    let plans: Vec<(u64, bool, u64, u64)> = sources
        .iter()
        .map(|source| {
            let text = std::fs::read(dir.join(source)).unwrap_or_default();
            let largest = if cfg!(target_os = "android") { largest_function(&text) } else { 0 };
            let (need, low) = plan(text.len() as u64, largest, cfg!(target_os = "android"));
            // everything that decides what the compiler makes of this file
            keys.push(identity.as_deref().map(|identity| {
                let mut flags: Vec<&str> = FLAGS.to_vec();
                if low {
                    flags.push("-O0");
                }
                flags.extend(if gcc { GCC_FLAGS } else { &[] });
                flags.extend(if cfg!(windows) { &[][..] } else { UNIX_FLAGS });
                cache_key(identity, &flags, &text)
            }));
            (need, low, text.len() as u64, largest)
        })
        .collect();
    let reused = AtomicUsize::new(0);
    let needs: Vec<u64> = plans.iter().map(|plan| plan.0).collect();
    if cfg!(target_os = "android") {
        let giants = plans.iter().filter(|plan| plan.1).count();
        log::info!(
            "3dsrecomp: {} files, {} with a function of {} KB or more compiled without optimization, {} compilers, free memory for the build {}",
            sources.len(),
            giants,
            GIANT_FUNCTION / 1000,
            jobs,
            budget.map_or("unknown".to_owned(), |b| format!("{} MB", b >> 20))
        );
    }
    // the biggest first, so that none of them starts last and holds the
    // others up
    let mut order: Vec<usize> = (0..sources.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(needs[i]));

    // the next of order to start, and the memory and compilers in use
    let state = Mutex::new((0usize, 0u64, 0usize));
    let freed = Condvar::new();
    let done = AtomicUsize::new(0);
    let stopped = AtomicBool::new(false);
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| loop {
                let index = {
                    let mut state = state.lock().unwrap();
                    loop {
                        let (next, using, running) = *state;
                        if stopped.load(Ordering::Relaxed) || next == order.len() {
                            break None;
                        }
                        let index = order[next];
                        if running == 0 || budget.is_none_or(|budget| using + needs[index] <= budget) {
                            *state = (next + 1, using + needs[index], running + 1);
                            break Some(index);
                        }
                        state = freed.wait(state).unwrap();
                    }
                };
                let Some(index) = index else { break };
                let source = &sources[index];
                let path = dir.join(source);
                let object = path.with_extension("o");
                let hit = matches!((cache, &keys[index]), (Some(cache), Some(key)) if restore(cache, key, &object));
                if hit {
                    reused.fetch_add(1, Ordering::Relaxed);
                }
                if !hit {
                let mut command = compiler.command();
                if background {
                    lower(&mut command);
                }
                if cfg!(target_os = "android") {
                    let (need, low, bytes, largest) = plans[index];
                    log::info!(
                        "3dsrecomp: compiling {source}: {} KB, largest function {} KB, {}, about {} MB of memory",
                        bytes >> 10,
                        largest >> 10,
                        if low { "-O0" } else { "-O2" },
                        need >> 20
                    );
                }
                let status = command
                    .args(FLAGS)
                    // a later -O wins: the files with a giant function (see GIANT_FUNCTION)
                    .args(if plans[index].1 { &["-O0"][..] } else { &[][..] })
                    .args(if gcc { GCC_FLAGS } else { &[] })
                    .args(if cfg!(windows) { &[][..] } else { UNIX_FLAGS })
                    .arg("-I")
                    .arg(dir)
                    .arg("-c")
                    .arg(&path)
                    .arg("-o")
                    .arg(path.with_extension("o"))
                    .status();
                if !status.as_ref().is_ok_and(|s| s.success()) {
                    log::warn!("3dsrecomp: {source}: the compiler ended with {status:?}");
                    failures.lock().unwrap().push(source.clone());
                } else if let (Some(cache), Some(key)) = (cache, &keys[index]) {
                    store(cache, key, &object);
                }
                }
                if !progress(done.fetch_add(1, Ordering::Relaxed) + 1, sources.len()) {
                    stopped.store(true, Ordering::Relaxed);
                }
                let mut state = state.lock().unwrap();
                state.1 -= needs[index];
                state.2 -= 1;
                freed.notify_all();
            });
        }
    });
    if stopped.into_inner() {
        return Err("stopped".to_owned());
    }
    let failures = failures.into_inner().unwrap();
    if !failures.is_empty() {
        return Err(format!("{} failed to compile, {}", failures.len(), failures.join(" ")));
    }
    if let Some(cache) = cache {
        let keep: HashSet<String> = keys.iter().flatten().cloned().collect();
        let removed = prune_cache(cache, &keep);
        log::info!(
            "3dsrecomp: {} of {} files came from the object cache, {} compiled, {} old objects removed from it",
            reused.load(Ordering::Relaxed),
            sources.len(),
            sources.len() - reused.load(Ordering::Relaxed),
            removed
        );
    }
    Ok(sources.iter().map(|source| dir.join(source).with_extension("o")).collect())
}

/// links objects into a shared library. on Windows gcc's runtime goes in
/// with it, so the DLL needs no other DLL beside it.
pub fn shared(compiler: &Compiler, objects: &[PathBuf], library: &Path) -> Result<(), String> {
    let mut command = compiler.command();
    if cfg!(windows) && compiler.is_gcc() {
        command.arg("-static-libgcc");
    }
    let library = std::path::absolute(library).map_err(|e| format!("linking failed, {e}"))?;
    let objects = from_folder(&mut command, objects);
    finished(command.arg("-shared").arg("-o").arg(library).args(objects).status(), "linking")
}

/// has command run in the folder objects are all in and gives their names
/// from there, their whole paths when they are not in one. a command line
/// on Windows holds 32767 characters, which the whole paths of the 600
/// objects of Monster Hunter 3 Ultimate or Pokémon Sun pass.
fn from_folder(command: &mut Command, objects: &[PathBuf]) -> Vec<PathBuf> {
    let folder = objects.first().and_then(|object| object.parent()).filter(|folder| !folder.as_os_str().is_empty());
    match folder.filter(|folder| objects.iter().all(|object| object.parent() == Some(*folder))) {
        Some(folder) => {
            command.current_dir(folder);
            objects.iter().map(|object| object.file_name().map_or_else(|| object.clone(), PathBuf::from)).collect()
        }
        None => objects.to_vec(),
    }
}

/// what a tool's run came to, an error saying why when it failed.
fn finished(status: std::io::Result<ExitStatus>, what: &str) -> Result<(), String> {
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{what} failed, {status}")),
        Err(error) => Err(format!("{what} failed, {error}")),
    }
}

/// puts objects into a static library.
pub fn archive(objects: &[PathBuf], library: &Path) -> Result<(), String> {
    // ar adds to what is there, which could hold objects no longer built
    if library.exists() {
        std::fs::remove_file(library).map_err(|e| format!("could not replace {}, {e}", library.display()))?;
    }
    let ar = std::env::var("AR")
        .ok()
        .filter(|name| !name.is_empty())
        .or_else(|| ["ar", "llvm-ar"].into_iter().find(|tool| Compiler::new(tool, &[]).runs()).map(str::to_owned))
        .unwrap_or_else(|| "ar".to_owned());
    let library = std::path::absolute(library).map_err(|e| format!("archiving failed, {e}"))?;
    let mut command = Command::new(&ar);
    let objects = from_folder(&mut command, objects);
    finished(command.arg("rcs").arg(library).args(objects).status(), "archiving")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cache_key_follows_the_source_the_flags_and_the_compiler() {
        let base = cache_key("clang 21|1000|", &["-O2"], b"int f(void){return 1;}");
        assert_eq!(base.len(), 32);
        assert_eq!(base, cache_key("clang 21|1000|", &["-O2"], b"int f(void){return 1;}"), "the same inputs, the same key");
        assert_ne!(base, cache_key("clang 21|1000|", &["-O2"], b"int f(void){return 2;}"), "other C");
        assert_ne!(base, cache_key("clang 21|1000|", &["-O0"], b"int f(void){return 1;}"), "other flags");
        assert_ne!(base, cache_key("clang 22|1000|", &["-O2"], b"int f(void){return 1;}"), "other compiler");
        // flags that run together are not the same flags as two
        assert_ne!(cache_key("c", &["-O2", "-w"], b"x"), cache_key("c", &["-O2-w"], b"x"));
    }

    #[test]
    fn the_object_cache_restores_what_was_stored_and_prunes_the_rest() {
        let dir = std::env::temp_dir().join(format!("3dsrecomp cache {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cache = ObjectCache { dir: dir.join("cache") };
        let object = dir.join("a.o");
        std::fs::write(&object, b"object a").unwrap();
        assert!(!restore(&cache, "k1", &object), "nothing stored yet");
        store(&cache, "k1", &object);
        std::fs::write(dir.join("b.o"), b"object b").unwrap();
        store(&cache, "k2", &dir.join("b.o"));
        // a file the build killed in the middle of storing, and a key no build wants
        std::fs::write(cache.dir.join("k3.tmp999"), b"half").unwrap();
        let wanted = dir.join("wanted.o");
        assert!(restore(&cache, "k1", &wanted));
        assert_eq!(std::fs::read(&wanted).unwrap(), b"object a");
        // restoring over a file that is there replaces it, and writing to a restored file leaves the cache alone
        std::fs::write(&wanted, b"stale").unwrap();
        assert_eq!(std::fs::read(cached(&cache, "k1")).unwrap(), b"object a", "the cache is not shared with the copy");
        assert!(restore(&cache, "k1", &wanted));
        assert_eq!(std::fs::read(&wanted).unwrap(), b"object a");
        let keep: HashSet<String> = ["k1".to_owned()].into();
        assert_eq!(prune_cache(&cache, &keep), 2, "k2 and the half-written one");
        assert!(restore(&cache, "k1", &wanted) && !restore(&cache, "k2", &wanted));
        // an empty object is no object
        std::fs::write(cached(&cache, "k4"), b"").unwrap();
        assert!(!restore(&cache, "k4", &wanted));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cc_names_a_program_and_what_goes_before_the_rest() {
        assert_eq!(Compiler::named("zig cc"), Compiler::new("zig", &["cc"]));
        assert_eq!(Compiler::named("gcc"), Compiler::new("gcc", &[]));
        // a program that is there stays whole, spaces and all
        let dir = std::env::temp_dir().join(format!("3dsrecomp cc {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("my cc");
        std::fs::write(&program, b"").unwrap();
        assert_eq!(Compiler::named(program.to_str().unwrap()), Compiler::new(&program, &[]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// a big game's objects link however long their paths are, on Windows
    /// too, where a command line holds 32767 characters.
    #[test]
    fn objects_link_however_long_their_paths_are() {
        let Some(compiler) = Compiler::find() else { return };
        let folder = format!("3dsrecomp {}{}", "a folder with a long name ".repeat(3), std::process::id());
        let dir = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        let sources: Vec<String> = (0..400).map(|i| format!("code{i:03}.c")).collect();
        for (i, source) in sources.iter().enumerate() {
            std::fs::write(dir.join(source), format!("int f{i}(void) {{ return {i}; }}\n")).unwrap();
        }
        let length: usize = sources.iter().map(|source| dir.join(source).with_extension("o").as_os_str().len() + 1).sum();
        assert!(length > 32_767, "the whole paths would not fit on a command line on Windows");
        let library = dir.join(if cfg!(windows) { "many.dll" } else { "libmany.so" });
        compile(&compiler, &dir, &sources, &library, &|_, _| true, false).unwrap();
        assert!(library.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_compiler_that_does_not_run_is_turned_down() {
        let error = check(Some(&Compiler::new("/nowhere/cc", &[]))).unwrap_err();
        assert!(error.starts_with("there is no C compiler (/nowhere/cc)"), "{error}");
    }
}

#[cfg(test)]
mod mikado_tests {
    use super::*;

    #[test]
    fn the_largest_function_is_found() {
        let text = b"#include \"recomp.h\"\n\nuint32_t f_0001(Context *ctx) {\n    STACK_CHECK();\n    a;\n}\n\nuint32_t f_0002(Context *ctx) {\n    STACK_CHECK();\n    b;\n    c;\n    d;\n    e;\n}\n";
        let second_start = text.windows(14).rposition(|w| w == b"uint32_t f_000").unwrap() as u64;
        assert_eq!(largest_function(text), text.len() as u64 - second_start, "the second function is the larger");
        assert_eq!(largest_function(b""), 0);
        assert_eq!(largest_function(b"no functions here\n"), 0);
    }

    /// on real generated C: MIKADO_GENERATED=<folder of code*.c>, prints each file's largest function
    #[test]
    #[ignore]
    fn real_files() {
        let Ok(folder) = std::env::var("MIKADO_GENERATED") else { return };
        let mut rows: Vec<(String, u64, u64)> = std::fs::read_dir(folder)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("code") && entry.file_name().to_string_lossy().ends_with(".c"))
            .map(|entry| {
                let text = std::fs::read(entry.path()).unwrap();
                (entry.file_name().to_string_lossy().into_owned(), text.len() as u64, largest_function(&text))
            })
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.2));
        for (name, bytes, largest) in rows.iter().take(8) {
            eprintln!("{name}: file {bytes}, largest function {largest}, giant {}", *largest >= GIANT_FUNCTION);
        }
        eprintln!("giants: {}", rows.iter().filter(|row| row.2 >= GIANT_FUNCTION).count());
    }

    #[test]
    fn upstream_is_unchanged_off_android() {
        assert_eq!(plan(2_000_000, 1_900_000, false), (1_200_000_000, false));
    }

    #[test]
    fn a_giant_function_is_compiled_without_optimization_on_android() {
        // 2.1 MB function in a 2.4 MB file (Apocalypse's code069): -O0, budgeted at the larger of the two figures
        // (about 3.3 GB) instead of the 6.4 GB -O2 would have been given
        let (need, low) = plan(2_360_000, 2_120_000, true);
        assert!(low);
        assert_eq!(need, (2_120_000 * ANDROID_PER_FUNCTION_O0).max(2_360_000 * ANDROID_PER_FILE));
        assert!(need < 2_120_000 * ANDROID_PER_FUNCTION_O2 / 1);
        // just under the limit: -O2, budgeted by its largest function
        let (need, low) = plan(1_500_000, GIANT_FUNCTION - 1, true);
        assert!(!low);
        assert_eq!(need, (GIANT_FUNCTION - 1) * ANDROID_PER_FUNCTION_O2);
        // many small functions: the file's size sets the budget
        let (need, low) = plan(2_260_000, 400_000, true);
        assert!(!low);
        assert_eq!(need, 2_260_000 * ANDROID_PER_FILE);
    }
}
