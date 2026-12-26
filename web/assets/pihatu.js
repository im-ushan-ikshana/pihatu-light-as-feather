// Pihatu engine for the typing demo and the online editor. No data is stored or transmitted.
"use strict";

/**
 * Loads the engine. Resolves to
 * - convert(text, modern): the finished text and the word in progress
 * - clean(text): the text without hidden characters, and how many were removed
 */
const loadPihatu = async () => {
  const code = Uint8Array.from(atob(PIHATU_ENGINE), c => c.charCodeAt(0));
  const { instance } = await WebAssembly.instantiate(code, {});
  const pihatu = instance.exports;
  const engine = pihatu.pihatu_new();
  // Layout of PihatuOutput, see pihatu-ffi/include/pihatu.h: two texts, then a number.
  const SIZE = 289;
  const COMMIT = pihatu.memory.grow(1) * 65536, PREEDIT = COMMIT + SIZE, STATE = COMMIT + 1024;
  const decoder = new TextDecoder();
  const read = at => {
    const bytes = new Uint8Array(pihatu.memory.buffer, at, SIZE);
    return bytes[0] ? decoder.decode(bytes.subarray(0, bytes.indexOf(0))) : "";
  };

  return {
    convert(text, modern = false) {
      let done = "", composing = false;
      pihatu.pihatu_reset(engine);
      pihatu.pihatu_set_modern_repaya(engine, modern);
      for (const character of text) {
        const point = character.codePointAt(0);
        composing = point < 128 && pihatu.pihatu_process_key(engine, point, 0, COMMIT) !== 0;
        if (point >= 128) pihatu.pihatu_flush(engine, COMMIT);
        done += read(COMMIT);
        if (!composing) done += character;
      }
      const word = composing ? read(PREEDIT) : "";
      pihatu.pihatu_output_clear(COMMIT);
      return [done, word];
    },
    clean(text) {
      new Uint32Array(pihatu.memory.buffer, STATE, 1)[0] = 0;
      let kept = "", removed = 0;
      for (const character of text) {
        if (pihatu.pihatu_allows(STATE, character.codePointAt(0))) kept += character;
        else removed++;
      }
      return [kept, removed];
    },
  };
};

/** Shows a conversion. The text is inserted as text and never interpreted as HTML. */
const showSinhala = (output, [done, word]) => {
  const composing = document.createElement("u");
  composing.textContent = word;
  output.replaceChildren(done, composing);
};

const loadedPihatu = typeof PIHATU_ENGINE === "string" && window.WebAssembly
  ? loadPihatu()
  : Promise.reject(new Error("WebAssembly is not available"));
loadedPihatu.catch(() => { /* Handled by the pages. */ });
