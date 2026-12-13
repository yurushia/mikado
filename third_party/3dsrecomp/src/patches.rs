//! Mikado patch: text patches to generated C, for the places an override can't reach.
//!
//! An override replaces a whole function, entered at its start. Some things a title does happen in the middle of a
//! function (an add in a battle-results function, a load inside a script native), where no override can stand. A
//! patch edits the C 3dsrecomp wrote for that spot instead. Each is anchored on the instruction comment 3dsrecomp
//! writes before the code of every instruction ("/* 0018CF84 E0817000 */": its address and its opcode), so a patch
//! fails loudly, and changes nothing, if the code at that address is not the code it was made for.
//!
//! Ported from smt4-recomp's tools/build/src/patch.rs (MIT), made general: the patches are data (see `parse`) that a
//! title ships beside its overrides, and `build` applies them between generating the C and compiling it.
//!
//! A patch file holds patches separated by a line of `---`. Each line is `key: "value"`, the value in double quotes
//! with `\n`, `\t`, `\"` and `\\` as escapes; lines that start with `#` and blank lines are ignored:
//!
//! ```text
//! patch: hero EXP from battle results
//! anchor: "/* 0018CF84 E0817000 */"
//! old: "    uint32_t m = reg0_;"
//! new: "    uint32_t m = smt4_boost_exp(ctx, reg0_); /* what it is */"
//! decl: "extern uint32_t smt4_boost_exp(Context *ctx, uint32_t gain);"
//! ```
//!
//! `old` must occur exactly once between the anchor and the next instruction comment, and is replaced by `new`.
//! Each `decl` is put before the first function of the file, unless the file has it already. Applying a patch that
//! is already in the file does nothing.

use std::path::Path;

/// one patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    /// what it does, for messages.
    pub name: String,
    /// the instruction comment it is anchored on.
    pub anchor: String,
    /// the text right after it, up to the next instruction comment, to replace.
    pub old: String,
    pub new: String,
    /// declarations the new text needs, put before the file's first function.
    pub decls: Vec<String>,
}

/// what applying a patch to one file's text did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Patched,
    Already,
}

fn unquote(value: &str, file: &str, line: usize) -> Result<String, String> {
    let value = value.trim();
    let inner = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| format!("{file}:{line}: the value is not in double quotes"))?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            other => return Err(format!("{file}:{line}: unknown escape \\{}", other.map_or(String::new(), String::from))),
        }
    }
    Ok(out)
}

/// the patches a file's text holds.
pub fn parse(file: &str, text: &str) -> Result<Vec<Patch>, String> {
    let mut patches = Vec::new();
    let mut current: Option<(usize, Patch)> = None;
    let finish = |current: &mut Option<(usize, Patch)>, patches: &mut Vec<Patch>| -> Result<(), String> {
        if let Some((line, patch)) = current.take() {
            if patch.anchor.is_empty() || patch.old.is_empty() || patch.new.is_empty() {
                return Err(format!("{file}:{line}: patch {:?} needs an anchor, an old and a new", patch.name));
            }
            patches.push(patch);
        }
        Ok(())
    };
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed == "---" {
            finish(&mut current, &mut patches)?;
            continue;
        }
        let (key, value) = trimmed.split_once(':').ok_or_else(|| format!("{file}:{line}: expected key: \"value\""))?;
        let value = unquote(value, file, line)?;
        let patch = &mut current.get_or_insert_with(|| (line, Patch { name: String::new(), anchor: String::new(), old: String::new(), new: String::new(), decls: Vec::new() })).1;
        match key.trim() {
            "patch" => patch.name = value,
            "anchor" => patch.anchor = value,
            "old" => patch.old = value,
            "new" => patch.new = value,
            "decl" => patch.decls.push(value),
            other => return Err(format!("{file}:{line}: unknown key {other:?}")),
        }
    }
    finish(&mut current, &mut patches)?;
    Ok(patches)
}

/// the patches in a file, or in every `.patch` file of a folder, in name order.
pub fn load(path: &Path) -> Result<Vec<Patch>, String> {
    let mut files = Vec::new();
    if path.is_dir() {
        let entries = std::fs::read_dir(path).map_err(|error| format!("could not read {}, {error}", path.display()))?;
        for entry in entries.flatten() {
            if entry.path().extension().is_some_and(|extension| extension == "patch") {
                files.push(entry.path());
            }
        }
        files.sort();
    } else {
        files.push(path.to_owned());
    }
    let mut patches = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|error| format!("could not read {}, {error}", file.display()))?;
        patches.extend(parse(&file.file_name().unwrap_or_default().to_string_lossy(), &text)?);
    }
    Ok(patches)
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    haystack.get(from..)?.windows(needle.len()).position(|window| window == needle).map(|at| at + from)
}

fn count(haystack: &[u8], needle: &[u8]) -> usize {
    let (mut n, mut at) = (0, 0);
    while let Some(found) = find(haystack, needle, at) {
        n += 1;
        at = found + needle.len();
    }
    n
}

/// where a file's first function starts, for the declarations: generated functions return `uint32_t` (interface
/// version 6 on) or `void` (earlier).
fn first_function(text: &[u8]) -> Option<usize> {
    [&b"\nuint32_t f_"[..], &b"\nvoid f_"[..]].iter().filter_map(|marker| find(text, marker, 0)).min().map(|at| at + 1)
}

/// applies one patch to a file's text, the anchor already known to be in it.
pub fn apply_text(text: &mut Vec<u8>, patch: &Patch) -> Result<Outcome, String> {
    let anchor = patch.anchor.as_bytes();
    let at = find(text, anchor, 0).ok_or_else(|| format!("{}: {} is gone", patch.name, patch.anchor))?;
    // up to the next instruction comment
    let window_end = find(text, b"/*", at + anchor.len()).ok_or_else(|| format!("{}: nothing after {}", patch.name, patch.anchor))?;
    // what the new text says before its own comment: if that is already near the anchor, it was applied
    let marker = patch.new.split("/*").next().unwrap_or("").trim().as_bytes();
    let near = &text[at..(at + anchor.len() + 400).min(text.len())];
    if find(near, marker, 0).is_some() {
        return Ok(Outcome::Already);
    }
    let window = &text[at..window_end];
    if count(window, patch.old.as_bytes()) != 1 {
        return Err(format!("{}: expected exactly one {:?} after {}", patch.name, patch.old, patch.anchor));
    }
    let old_at = at + find(window, patch.old.as_bytes(), 0).unwrap();
    text.splice(old_at..old_at + patch.old.len(), patch.new.bytes());
    let missing: String = patch.decls.iter().filter(|decl| find(text, decl.as_bytes(), 0).is_none()).map(|decl| format!("{decl}\n")).collect();
    if !missing.is_empty() {
        let first = first_function(text).ok_or_else(|| format!("{}: no generated function to put the declarations before", patch.name))?;
        text.splice(first..first, missing.bytes());
    }
    Ok(Outcome::Patched)
}

/// applies the patches to the generated files named in sources (the ones called `code*.c`, inside dir): each
/// patch's anchor must be in exactly one of them. Nothing is written unless every patch applies. Gives how many
/// patches changed something.
pub fn apply(dir: &Path, sources: &[String], patches: &[Patch]) -> Result<usize, String> {
    let files: Vec<&String> = sources.iter().filter(|name| name.starts_with("code") && name.ends_with(".c")).collect();
    let mut texts: Vec<Option<Vec<u8>>> = vec![None; files.len()];
    let read = |index: usize, texts: &mut Vec<Option<Vec<u8>>>| -> Result<(), String> {
        if texts[index].is_none() {
            let path = dir.join(files[index]);
            texts[index] = Some(std::fs::read(&path).map_err(|error| format!("could not read {}, {error}", path.display()))?);
        }
        Ok(())
    };
    // the file each patch goes in
    let mut homes = Vec::new();
    for patch in patches {
        let mut hits = Vec::new();
        for index in 0..files.len() {
            read(index, &mut texts)?;
            if find(texts[index].as_ref().unwrap(), patch.anchor.as_bytes(), 0).is_some() {
                hits.push(index);
            }
        }
        match hits[..] {
            [index] => homes.push(index),
            _ => return Err(format!("{}: anchor {:?} found in {} files, expected 1", patch.name, patch.anchor, hits.len())),
        }
    }
    let mut changed = std::collections::BTreeSet::new();
    let mut applied = 0;
    for (patch, &index) in patches.iter().zip(&homes) {
        if apply_text(texts[index].as_mut().unwrap(), patch)? == Outcome::Patched {
            changed.insert(index);
            applied += 1;
        }
    }
    for index in changed {
        let path = dir.join(files[index]);
        std::fs::write(&path, texts[index].as_ref().unwrap()).map_err(|error| format!("could not write {}, {error}", path.display()))?;
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GENERATED: &str = "#include \"recomp.h\"\n#include \"functions.h\"\n\nuint32_t f_0018CF00(Context *ctx) {\n/* 0018CF84 E0817000 */\n    uint32_t m = reg0_;\n    reg7_ = reg1_ + m;\n/* 0018CF88 E5847000 */\n    uint32_t m = reg0_;\n}\n";

    fn hero() -> Patch {
        Patch {
            name: "hero EXP".into(),
            anchor: "/* 0018CF84 E0817000 */".into(),
            old: "    uint32_t m = reg0_;".into(),
            new: "    uint32_t m = boost(ctx, reg0_); /* mikado */".into(),
            decls: vec!["extern uint32_t boost(Context *ctx, uint32_t gain);".into()],
        }
    }

    #[test]
    fn a_patch_replaces_the_text_after_its_anchor_only() {
        let mut text = GENERATED.as_bytes().to_vec();
        assert_eq!(apply_text(&mut text, &hero()).unwrap(), Outcome::Patched);
        let text = String::from_utf8(text).unwrap();
        // the first one, after the anchor, changed; the same text after the next instruction's comment did not
        assert_eq!(text.matches("boost(ctx, reg0_)").count(), 1);
        assert!(text.contains("/* 0018CF84 E0817000 */\n    uint32_t m = boost(ctx, reg0_); /* mikado */"));
        assert!(text.contains("/* 0018CF88 E5847000 */\n    uint32_t m = reg0_;"));
    }

    #[test]
    fn its_declaration_goes_before_the_first_function_and_only_once() {
        let mut text = GENERATED.as_bytes().to_vec();
        apply_text(&mut text, &hero()).unwrap();
        let text = String::from_utf8(text).unwrap();
        let decl = text.find("extern uint32_t boost(").unwrap();
        assert!(decl < text.find("uint32_t f_0018CF00").unwrap() && decl > text.find("#include \"functions.h\"").unwrap());
        let mut again = text.into_bytes();
        assert_eq!(apply_text(&mut again, &hero()).unwrap(), Outcome::Already);
        assert_eq!(String::from_utf8(again).unwrap().matches("extern uint32_t boost(").count(), 1);
        // a file whose functions return void (interface 5 and before) works the same
        let mut old = "#include \"recomp.h\"\n\nvoid f_0018CF00(Context *ctx) {\n/* 0018CF84 E0817000 */\n    uint32_t m = reg0_;\n/* next */\n}\n".as_bytes().to_vec();
        apply_text(&mut old, &hero()).unwrap();
        let old = String::from_utf8(old).unwrap();
        assert!(old.find("extern uint32_t boost(").unwrap() < old.find("void f_0018CF00").unwrap());
    }

    #[test]
    fn a_patch_for_other_code_fails_and_changes_nothing() {
        let mut text = GENERATED.replace("E0817000", "E0817001").into_bytes();
        let before = text.clone();
        let error = apply_text(&mut text, &hero()).unwrap_err();
        assert!(error.contains("is gone"), "{error}");
        assert_eq!(text, before);
        // the text after the anchor is not what the patch expects, or is there twice
        let mut other = GENERATED.replace("    uint32_t m = reg0_;\n    reg7_", "    uint32_t k = reg0_;\n    reg7_").into_bytes();
        assert!(apply_text(&mut other, &hero()).unwrap_err().contains("expected exactly one"));
        let mut twice = GENERATED.replace("    reg7_ = reg1_ + m;", "    uint32_t m = reg0_;").into_bytes();
        assert!(apply_text(&mut twice, &hero()).unwrap_err().contains("expected exactly one"));
    }

    #[test]
    fn patch_files_parse_with_escapes_comments_and_several_patches() {
        let text = "# a comment\npatch: \"one\"\nanchor: \"/* 1 A */\"\nold: \"  a;\"\nnew: \"  b;\\n  c; /* x \\\"y\\\" */\"\ndecl: \"extern int b;\"\ndecl: \"extern int c;\"\n---\npatch: \"two\"\nanchor: \"/* 2 B */\"\nold: \"x\"\nnew: \"y\"\n";
        let patches = parse("t.patch", text).unwrap();
        assert_eq!(patches.len(), 2);
        assert_eq!(patches[0].new, "  b;\n  c; /* x \"y\" */");
        assert_eq!(patches[0].decls, ["extern int b;", "extern int c;"]);
        assert_eq!((patches[1].name.as_str(), patches[1].anchor.as_str()), ("two", "/* 2 B */"));
        for bad in ["anchor: /* x */\n", "patch: \"p\"\nanchor: \"a\"\nold: \"o\"\n", "bogus: \"x\"\n", "patch: \"p\"\nanchor: \"a\\q\"\n"] {
            assert!(parse("bad.patch", bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn apply_finds_each_patch_s_one_file_and_writes_only_when_all_apply() {
        let dir = std::env::temp_dir().join(format!("mikado-patches-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("code000.c"), "#include \"recomp.h\"\n\nuint32_t f_1(Context *ctx) {\n/* 00000010 AAAAAAAA */\n    x = 1;\n/* 00000014 BBBBBBBB */\n}\n").unwrap();
        std::fs::write(dir.join("code001.c"), GENERATED).unwrap();
        let sources = vec!["code000.c".to_owned(), "code001.c".to_owned(), "entries.c".to_owned()];
        let first = Patch { name: "p1".into(), anchor: "/* 00000010 AAAAAAAA */".into(), old: "    x = 1;".into(), new: "    x = 2;".into(), decls: vec![] };
        assert_eq!(apply(&dir, &sources, &[first.clone(), hero()]).unwrap(), 2);
        assert!(std::fs::read_to_string(dir.join("code000.c")).unwrap().contains("x = 2;"));
        assert!(std::fs::read_to_string(dir.join("code001.c")).unwrap().contains("boost(ctx, reg0_)"));
        // applied again: nothing changes
        assert_eq!(apply(&dir, &sources, &[first, hero()]).unwrap(), 0);
        // one patch that can't apply: the others are not written either
        let missing = Patch { name: "p3".into(), anchor: "/* 99999999 CCCCCCCC */".into(), old: "q".into(), new: "r".into(), decls: vec![] };
        let fresh = Patch { name: "p4".into(), anchor: "/* 00000014 BBBBBBBB */".into(), old: "}".into(), new: "}\n".into(), decls: vec![] };
        let before = std::fs::read(dir.join("code000.c")).unwrap();
        assert!(apply(&dir, &sources, &[fresh, missing]).unwrap_err().contains("found in 0 files"));
        assert_eq!(std::fs::read(dir.join("code000.c")).unwrap(), before);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
