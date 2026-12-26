// Online editor. The text exists only in this page and is lost when it is closed.
"use strict";

(async () => {
  const $ = id => document.getElementById(id);
  const input = $("latin"), output = $("sinhala"), note = $("note"), count = $("count");
  const buttons = [$("copy"), $("save"), $("clear")];
  const limit = input.maxLength, number = new Intl.NumberFormat("en");

  let pihatu;
  try {
    pihatu = await loadedPihatu;
  } catch {
    note.textContent = "This browser cannot run the editor, because WebAssembly is not available.";
    return;
  }

  let result = "", unsaved = false;
  const say = text => { note.textContent = text; };

  /** Text in braces stays in Latin letters. */
  const convert = text => {
    let done = "", word = "";
    for (const part of text.split(/(\{[^{}]*\})/)) {
      if (word) [done, word] = [done + word, ""];
      if (part.startsWith("{") && part.endsWith("}")) { done += part.slice(1, -1); continue; }
      const [finished, composing] = pihatu.convert(part, $("modern").checked);
      done += finished;
      word = composing;
    }
    return [done, word];
  };

  const update = () => {
    const [text, removed] = pihatu.clean(input.value);
    if (removed) {
      const end = input.value.length - input.selectionEnd;
      input.value = text;
      input.selectionStart = input.selectionEnd = Math.max(0, text.length - end);
      say(removed === 1 ? "One invisible character was removed." : `${number.format(removed)} invisible characters were removed.`);
    } else if (text.length >= limit) {
      say(`The limit of ${number.format(limit)} characters has been reached.`);
    } else {
      say("");
    }
    const converted = convert(text);
    result = converted.join("");
    showSinhala(output, converted);
    // Shown only while there is text.
    count.hidden = !text;
    count.textContent = `${number.format(limit - text.length)} characters left`;
    count.classList.toggle("full", text.length >= limit * 0.95);
    for (const button of buttons) button.disabled = !text;
    unsaved = text !== "";
  };

  input.addEventListener("input", update);
  $("modern").addEventListener("change", update);

  $("copy").addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(result);
      unsaved = false;
      say("Copied.");
    } catch {
      // Without permission: select the text for the user to copy.
      getSelection().selectAllChildren(output);
      say("Press Ctrl+C to copy the selected text.");
    }
  });
  $("save").addEventListener("click", () => {
    const link = document.createElement("a");
    // The byte order mark helps older Windows programs to recognise UTF-8.
    link.href = URL.createObjectURL(new Blob(["\uFEFF", result.replaceAll("\n", "\r\n")], { type: "text/plain;charset=utf-8" }));
    link.download = "sinhala.txt";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 10000);
    unsaved = false;
    say("Saved as sinhala.txt.");
  });
  $("clear").addEventListener("click", () => {
    input.value = "";
    update();
    input.focus();
  });

  // Letters below the editor insert their keys at the cursor.
  document.querySelector(".palette").addEventListener("click", event => {
    const button = event.target.closest("button[data-keys]");
    if (!button || input.value.length + button.dataset.keys.length > limit) return;
    input.setRangeText(button.dataset.keys, input.selectionStart, input.selectionEnd, "end");
    update();
    input.focus();
  });

  addEventListener("beforeunload", event => { if (unsaved) event.preventDefault(); });
  update();
  document.documentElement.classList.add("ready");
})();
