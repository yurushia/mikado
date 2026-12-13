/* Host test of SMT IV's override C (overrides/multipliers.c, overrides/recruit.c) against a stand-in for the generated
   environment. No game code or data: it checks the control-byte logic and what each hook returns.
   Build and run (from titles/00040000000E5C00):
     gcc -Wall -Wextra -DMIKADO_TEST_CLOCK -I tests/stub tests/overrides_test.c -o overrides_test && ./overrides_test */
#include <stdio.h>
#include <stdint.h>

#include "overrides.h"

/* sparse guest memory: a few bytes and words by address */
typedef struct { uint32_t address; uint32_t value; int wide; } Cell;
static Cell cells[64];
static int cell_count;
static Cell *cell(uint32_t address, int wide) {
    for (int i = 0; i < cell_count; i++) if (cells[i].address == address && cells[i].wide == wide) return &cells[i];
    cells[cell_count] = (Cell){ address, 0, wide };
    return &cells[cell_count++];
}
uint8_t mem_read8(Context *ctx, uint32_t address) { (void)ctx; return (uint8_t)cell(address, 0)->value; }
void mem_write8(Context *ctx, uint32_t address, uint8_t value) { (void)ctx; cell(address, 0)->value = value; }
uint32_t mem_read32(Context *ctx, uint32_t address) { (void)ctx; return cell(address, 1)->value; }
void mem_write32(Context *ctx, uint32_t address, uint32_t value) { (void)ctx; cell(address, 1)->value = value; }

/* the test's clock, and what the original functions were called with */
static uint64_t test_clock;
static uint64_t now_ms(void) { return test_clock; }
static uint32_t original_r0;
static int original_calls;
static uint32_t original_0x00295EAC(Context *ctx) { original_r0 = ctx->r[0]; original_calls++; return 0x1234; }
static uint32_t original_0x00295EA8(Context *ctx) { original_r0 = ctx->r[0]; original_calls++; return 0x1235; }
static uint32_t original_0x0026E8A0(Context *ctx) { original_r0 = ctx->r[0]; original_calls++; return 0x1236; }

#include "../overrides/multipliers.c"
#include "../overrides/recruit.c"

static int failures, checks;
#define CHECK(cond, what) do { checks++; if (!(cond)) { printf("FAIL %s\n", what); failures++; } else printf("ok   %s\n", what); } while (0)

static void reset(void) {
    cell_count = 0; test_clock = 1000000; original_calls = 0;
    macca_knob.cached = hero_exp_knob.cached = app_knob.cached = demon_exp_knob.cached = 0;
    cached = 0;
}
static uint32_t macca(uint32_t gain) { Context c = {{0}}; c.r[0] = gain; override_0x00295EAC(&c); return original_r0; }
static uint32_t macca_nop(uint32_t gain) { Context c = {{0}}; c.r[0] = gain; override_0x00295EA8(&c); return original_r0; }
static uint32_t app(uint32_t gain) { Context c = {{0}}; c.r[0] = gain; override_0x0026E8A0(&c); return original_r0; }
static void set(uint32_t address, uint8_t value) { Context c = {{0}}; mem_write8(&c, address, value); }
static uint8_t get(uint32_t address) { Context c = {{0}}; return mem_read8(&c, address); }

int main(void) {
    Context ctx = {{0}};

    reset();
    CHECK(macca(100) == 100 && macca_nop(100) == 100 && app(7) == 7, "everything off: addMacca and addAppPoints get what the game passed");
    CHECK(smt4_boost_exp(&ctx, 50) == 50, "everything off: hero EXP is unchanged");
    mem_write32(&ctx, 0x1000, 30);
    CHECK(smt4_boost_demon_exp(&ctx, 0x1000) == 30 && mem_read32(&ctx, 0x1000) == 30, "everything off: demon EXP is unchanged and nothing is written");
    CHECK(smt4_talk_debug(&ctx, 12, 0) == 0 && smt4_talk_debug(&ctx, 20, 0) == 0 && smt4_talk_debug(&ctx, 3, 99) == 99, "everything off: the talk debug settings are the game's own");
    CHECK(original_calls == 3, "the original function always runs");

    reset();
    set(CTRL_MACCA, 2);
    CHECK(macca(100) == 200 && get(CTRL_MACCA) == 0, "Macca x2 doubles a gain and clears its byte");
    test_clock += 50;
    CHECK(macca(100) == 200, "a second gain within 100 ms (the same frame) is doubled too");
    test_clock += 100;
    CHECK(macca(100) == 100, "after the window with nothing writing the byte, back to x1 (turned off)");
    set(CTRL_MACCA, 5);
    CHECK(macca_nop(10) == 50, "the NOP entry at 0x00295EA8 is boosted as well, x5");

    reset();
    set(CTRL_MACCA, 3);
    CHECK(macca(-500) == (uint32_t)-500 && get(CTRL_MACCA) == 3, "spending is not multiplied, and does not use up the byte");
    CHECK(macca(0) == 0 && get(CTRL_MACCA) == 3, "a gain of 0 is left alone");
    CHECK(macca(0x7FFFFFFF) == 0x7FFFFFFF, "a huge gain saturates instead of wrapping");
    set(CTRL_MACCA, 5);
    CHECK(macca(0x60000000) == 0x7FFFFFFF, "x5 of 0x60000000 saturates at the largest positive value");

    reset();
    set(CTRL_HERO_EXP, 3);
    CHECK(smt4_boost_exp(&ctx, 1000) == 3000 && get(CTRL_HERO_EXP) == 0, "Hero EXP x3");
    set(CTRL_MACCA, 2); set(CTRL_APP_POINTS, 5); set(CTRL_DEMON_EXP, 0);
    CHECK(smt4_boost_exp(&ctx, 1000) == 3000, "a knob's window is its own (hero EXP still x3 within 100 ms)");
    CHECK(app(10) == 50 && macca(10) == 20, "App Points x5 and Macca x2 each use their own byte");

    reset();
    mem_write32(&ctx, 0x2000, 30);
    set(CTRL_DEMON_EXP, 3);
    CHECK(smt4_boost_demon_exp(&ctx, 0x2000) == 90 && mem_read32(&ctx, 0x2000) == 90, "Demon EXP x3 returns the boosted gain and writes it back");
    CHECK(mem_read32(&ctx, 0x2000) == 90 && get(CTRL_DEMON_EXP) == 0, "so the undo at 0x0018D230, which re-reads it, sees the same value");

    reset();
    set(CTRL_RECRUIT, 1);
    CHECK(smt4_talk_debug(&ctx, 12, 0) == 1 && get(CTRL_RECRUIT) == 0, "Easy Recruit: every answer works, and the byte is cleared");
    CHECK(smt4_talk_debug(&ctx, 15, 0) == 2 && smt4_talk_debug(&ctx, 16, 0) == 2, "it doesn't take the gift and run or cut the talk short");
    CHECK(smt4_talk_debug(&ctx, 20, 0) == 1 && smt4_talk_debug(&ctx, 22, 0) == 1 && smt4_talk_debug(&ctx, 24, 0) == 1, "refusing, or not having what it asks, still goes well; no anger at a robbery");
    CHECK(smt4_talk_debug(&ctx, 7, 5) == 0 && smt4_talk_debug(&ctx, 21, 5) == 0 && smt4_talk_debug(&ctx, 23, 5) == 0, "not angry, giving doesn't fail, it doesn't run away");
    CHECK(smt4_talk_debug(&ctx, 3, 99) == 99 && smt4_talk_debug(&ctx, 0, 1) == 1, "every other debug setting, FTALK included, is the game's own");
    test_clock += 150;
    CHECK(smt4_talk_debug(&ctx, 12, 0) == 0, "turned off (no writes for over 100 ms): the game's own value again");

    reset();
    set(CTRL_RECRUIT, 1);
    smt4_talk_debug(&ctx, 12, 0);
    test_clock += 50;
    CHECK(smt4_talk_debug(&ctx, 20, 0) == 1, "several checks in one frame all see it on");

    printf("\n%d checks, %d failed\n", checks, failures);
    return failures != 0;
}
