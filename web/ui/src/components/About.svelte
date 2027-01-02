<script lang="ts">
  import Dialog from "./Dialog.svelte";

  let dialog: Dialog;

  export function open() {
    dialog.open();
  }

  const REPOSITORY = "https://github.com/benjamin-small/sixty-five-o-two-emulator";
  const OPEN_ROMS = `${REPOSITORY}/tree/main/crates/roms/open-roms`;
  // The commit named in crates/roms/open-roms/SOURCE.md.
  const OPEN_ROMS_SOURCE =
    "https://github.com/MEGA65/open-roms/tree/ad178dbe4d48cd6a317737a8e0e7e662f7e33d32";
</script>

<Dialog bind:this={dialog} title="About this page">
  <p>
    The 6502 is the processor that ran the Commodore 64, the Nintendo Entertainment System, the
    Apple II and many others. This page runs a whole C64 or NES in your browser, one clock cycle
    at a time, so you can play a game on it and see how it works while you do. It also has a PC
    that runs small <a href="{REPOSITORY}/blob/main/docs/dos.md">programs for MS-DOS</a>, yours included.
  </p>
  <p>
    It is free to use, change and learn from, under the MIT license.
    <a href={REPOSITORY}>Read the source on GitHub</a>, or start with
    how <a href="{REPOSITORY}/tree/main/roms/pellet-eater">Pellet Eater</a>,
    <a href="{REPOSITORY}/tree/main/roms/turnip-patrol">Turnip Patrol</a> and
    <a href="{REPOSITORY}/tree/main/roms/koi-pond">Koi Pond</a> were written for the
    C64, and <a href="{REPOSITORY}/tree/main/roms/deep-roots">Deep Roots</a>,
    <a href="{REPOSITORY}/tree/main/roms/night-train">Night Train</a> and
    <a href="{REPOSITORY}/tree/main/roms/stained-glass">Stained Glass</a> for the NES, and
    <a href="{REPOSITORY}/tree/main/roms/keepers-light">Keeper's Light</a> for a PC. There are also
    guides to <a href="{REPOSITORY}/blob/main/docs/cartridges.md">the hardware inside cartridges</a>,
    to <a href="{REPOSITORY}/blob/main/docs/sound.md">how the NES makes sound</a> and
    <a href="{REPOSITORY}/blob/main/docs/sound-c64.md">how the C64 does</a>, and to <a href="{REPOSITORY}/blob/main/docs/basic.md">writing your own programs in BASIC</a>.
  </p>
  <p>
    You can reach the running machine from your browser's developer console: it is called
    <code>c64</code>, <code>nes</code> or <code>pc</code>. <a href="{REPOSITORY}/tree/main/crates/wasm">What the first two can do</a>,
    and <a href="{REPOSITORY}/tree/main/crates/wasm-pc">the PC</a>.
  </p>

  <h3>Made with</h3>
  <ul>
    <li>
      <a href={OPEN_ROMS_SOURCE}>MEGA65 Open ROMs</a>, a free replacement for the C64's system
      software, by Paul Gardner-Stephen, Roman Standzikowski and others, under the
      <a href={OPEN_ROMS}>GNU LGPL, version 3 or later</a>. You can use other ROMs in its place.
    </li>
    <li>
      <a href="https://github.com/microsoft/BASIC-M6502">BASIC-M6502</a>, Copyright (c) Microsoft
      Corporation, under <a href="{REPOSITORY}/blob/main/roms/basic/LICENSE">the MIT license</a>.
      The BASIC here is <a href="{REPOSITORY}/tree/main/roms/basic">adapted from it</a>.
    </li>
    <li>
      <a href="{import.meta.env.BASE_URL}licenses.md">Svelte</a>, and the Rust packages
      <a href="https://github.com/wasm-bindgen/wasm-bindgen">wasm-bindgen</a> and
      <a href="https://github.com/serde-rs/serde">serde</a>.
    </li>
    <li>
      Sort, Find, Debug, the Macro Assembler and the Linker, from
      <a href="https://github.com/microsoft/MS-DOS">MS-DOS</a>, Copyright (c) Microsoft Corporation, under
      <a href="{REPOSITORY}/blob/main/crates/roms/ms-dos/LICENSE">the MIT license</a>.
    </li>
    <li>The PC's letters are from <a href="http://viznut.fi/unscii/">Unscii</a>, by viznut, in the public domain.</li>
    <li>C64 colors as measured by Philip "Pepto" Timmermann.</li>
  </ul>

  <p>
    This page loads nothing from other sites and doesn't track you. It isn't connected with
    Commodore, Microsoft or Nintendo.
  </p>
</Dialog>

<style>
  h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
  }

  ul {
    display: grid;
    gap: 0.5rem;
    margin: 0;
    padding-left: 1.25rem;
  }

  code {
    font-family: var(--mono);
  }
</style>
