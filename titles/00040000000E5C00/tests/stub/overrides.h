/* A stand-in for the overrides.h and recomp.h 3dsrecomp generates, just enough to run the override C files on a PC
   (tests/overrides_test.c). */
#pragma once
#include <stdint.h>
#include <string.h>

typedef struct Context { uint32_t r[16]; } Context;

#define RECOMP_OVERRIDE(address) uint32_t override_##address(Context *ctx)
#define RECOMP_ORIGINAL(address) original_##address
#define TAIL_CALL(code) do { return (code)(ctx); } while (0)

uint8_t mem_read8(Context *ctx, uint32_t address);
void mem_write8(Context *ctx, uint32_t address, uint8_t value);
uint32_t mem_read32(Context *ctx, uint32_t address);
void mem_write32(Context *ctx, uint32_t address, uint32_t value);
