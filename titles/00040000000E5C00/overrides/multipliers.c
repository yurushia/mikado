/* Resource multipliers for Shin Megami Tensei IV (USA, code build rev0): Macca, hero EXP, demon EXP and App Points,
 * x2, x3 or x5, chosen in Mikado's COMP menu (Apps > the multiplier rows) and applied after Apply and restart.
 *
 * Ported from smt4-recomp's overrides/multipliers.c (MIT, Invictus-potens), where it was played for 15+ hours.
 * What changed for Mikado: it builds against 3dsrecomp's interface version 8 (an override ends by returning where the
 * original does, TAIL_CALL, not a trailing CALL), the hook that logged each boost to the host is gone, and the clock
 * can be replaced by a test's (MIKADO_TEST_CLOCK). How each hook was found: smt4-recomp's docs/MULTIPLIERS.md, kept in
 * this workspace's upstream/ copy.
 *
 * Control bytes. Mikado's built-in enhancements "Macca x2" ... write a multiplier into a control byte every frame
 * (crates/zakuro-core/src/enhancements.txt, "204EFF00 00000002"). The bytes live in the slack between the end of .bss
 * (0x004EFE34) and the end of its last page (0x004F0000): mapped, zeroed, and never used by the game.
 *
 * Turning an enhancement off stops the writes, but a save state saved while it was on still holds its byte, so a hook
 * zeroes the byte after reading it and keeps the value for KEEP_MS, to cover several gains in one frame. With the
 * enhancement off nothing writes the byte again, so it reads 0 and the multiplier is 1.
 *
 * Only positive gains are boosted; spending and losses are untouched. With every byte 0 each hook returns what it was
 * given and the game plays as it always did.
 */

#include <stdint.h>
#include <time.h>
#include "overrides.h"

#define CTRL_MACCA      0x004EFF00u
#define CTRL_HERO_EXP   0x004EFF01u
#define CTRL_APP_POINTS 0x004EFF02u
#define CTRL_DEMON_EXP  0x004EFF03u

/* a cheat rewrites its byte every frame, ~16-33 ms */
#define KEEP_MS 100

typedef struct {
    uint32_t address;
    uint8_t cached;
    uint64_t at_ms;
} Knob;

static Knob macca_knob = { CTRL_MACCA, 0, 0 };
static Knob hero_exp_knob = { CTRL_HERO_EXP, 0, 0 };
static Knob app_knob = { CTRL_APP_POINTS, 0, 0 };
static Knob demon_exp_knob = { CTRL_DEMON_EXP, 0, 0 };

#ifndef MIKADO_TEST_CLOCK
/* milliseconds from a steady clock */
#ifdef _WIN32
unsigned long long __stdcall GetTickCount64(void);
static uint64_t now_ms(void) {
    return GetTickCount64();
}
#else
static uint64_t now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000u + (uint64_t)ts.tv_nsec / 1000000u;
}
#endif
#endif

/* the multiplier a knob's enhancement asks for, 1 when it is off */
static uint32_t knob_read(Context *ctx, Knob *knob) {
    uint8_t value = mem_read8(ctx, knob->address);
    uint64_t now = now_ms();
    if (value) {
        knob->cached = value;
        knob->at_ms = now;
        mem_write8(ctx, knob->address, 0);
        return value;
    }
    if (knob->cached && now - knob->at_ms < KEEP_MS)
        return knob->cached;
    knob->cached = 0;
    return 1;
}

/* a positive gain times its knob's multiplier, saturating */
static uint32_t boost(Context *ctx, Knob *knob, uint32_t gain) {
    if ((int32_t)gain <= 0) return gain;
    uint32_t mult = knob_read(ctx, knob);
    if (mult <= 1) return gain;
    int64_t boosted = (int64_t)(int32_t)gain * mult;
    if (boosted > INT32_MAX) boosted = INT32_MAX;
    return (uint32_t)boosted;
}

/* addMacca(int32 delta), delta in r0. Fetches &macca from a no-argument getter, adds, notes positive deltas in a
 * macca-earned counter, clamps to [0, max]. Battle rewards and shops enter at 0x00295EAC; 0x00295EA8 is a NOP
 * (mov r0,r0) right before it that a few callers enter at instead. */
RECOMP_OVERRIDE(0x00295EAC) {
    ctx->r[0] = boost(ctx, &macca_knob, ctx->r[0]);
    TAIL_CALL(RECOMP_ORIGINAL(0x00295EAC));
}

RECOMP_OVERRIDE(0x00295EA8) {
    ctx->r[0] = boost(ctx, &macca_knob, ctx->r[0]);
    TAIL_CALL(RECOMP_ORIGINAL(0x00295EA8));
}

/* addAppPoints(int32 delta), delta in r0. Adds to the lifetime-earned counter and the current points, then clamps the
 * current value to the max. */
RECOMP_OVERRIDE(0x0026E8A0) {
    ctx->r[0] = boost(ctx, &app_knob, ctx->r[0]);
    TAIL_CALL(RECOMP_ORIGINAL(0x0026E8A0));
}

/* Hero EXP from a battle. The battle-results function (f_0018BFEC) adds it inline, hero.exp + results[+0x35B4], at
 * 0x0018CF84, which isn't a function entry, so patches/smt4.patch rewrites that add to call this. */
uint32_t smt4_boost_exp(Context *ctx, uint32_t gain) {
    return boost(ctx, &hero_exp_knob, gain);
}

/* Demon EXP from a battle. Further down the same function, a loop over the 24 stock slots does, for each demon:
 *     gain = results[0x35B8 + id*4]     (0x0018D190, pointer kept on stack)
 *     demon.exp += gain                 (0x0018D194, demon struct +0x30)
 * and in some cases undoes it at 0x0018D230 by re-reading the gain through that pointer. So the gain is boosted where
 * it's loaded and written back, and every later read, the undo included, sees the same value. patches/smt4.patch
 * turns that load into a call to this. */
uint32_t smt4_boost_demon_exp(Context *ctx, uint32_t address) {
    uint32_t gain = mem_read32(ctx, address);
    uint32_t boosted = boost(ctx, &demon_exp_knob, gain);
    if (boosted != gain)
        mem_write32(ctx, address, boosted);
    return boosted;
}
