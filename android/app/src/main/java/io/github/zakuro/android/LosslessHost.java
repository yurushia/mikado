package io.github.zakuro.android;

/**
 * A screen that can import the player's own Lossless.dll for frame generation (LosslessImport): the library (the game list)
 * and, in Mikado, the game itself (Game, through its COMP menu). SettingsDialog offers the import from either.
 */
interface LosslessHost {
    /** Opens a file picker for Lossless.dll; the import runs when a file is chosen. */
    void importLossless();
}
