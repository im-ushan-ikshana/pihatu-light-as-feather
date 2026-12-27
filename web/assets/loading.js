// The opening of each page: the ink drawing of a feather gains a barb whenever a file has arrived.
// The page opens when all of them are there, or after eight seconds. Without this script it is open
// from the start. No data is stored or transmitted.
"use strict";

const OPENING = (() => {
  // In milliseconds, the longest from the click on. If everything is there soon, as on later visits, there is no drawing.
  const SOON = 350, LONGEST = 8000;
  const root = document.documentElement;
  let files = 0, arrived = 0, listed = false, open;
  const opened = new Promise(done => { open = done; });

  // A file that is missing must not keep the page closed.
  const wait = file => {
    files++;
    const done = () => { arrived++; };
    file.then(done, done);
    return file;
  };

  // Everything the page shows, wherever on it: pictures, those in the styles, and typefaces.
  const list = () => {
    for (const image of document.images) {
      image.loading = "eager";
      wait(image.decode());
    }
    const addresses = new Set();
    for (const element of document.body.querySelectorAll("*")) {
      if (element.checkVisibility && !element.checkVisibility()) continue;
      for (const part of [null, "::before", "::after"]) {
        const { backgroundImage } = getComputedStyle(element, part);
        for (const [, address] of backgroundImage.matchAll(/url\("(.+?)"\)/g)) addresses.add(address);
      }
    }
    for (const address of addresses) {
      const image = new Image();
      image.src = address;
      wait(image.decode());
    }
    void document.body.offsetHeight; // The layout is what requests the typefaces.
    wait(document.fonts.ready).then(() => root.classList.add("lettered"));
    wait(new Promise(done => addEventListener("load", done)));
    listed = true;
  };

  const draw = () => {
    const sheet = document.querySelector(".loading"), barbs = sheet.querySelectorAll("g path");
    const calm = matchMedia("(prefers-reduced-motion: reduce)").matches, began = performance.now();
    for (const barb of barbs) {
      // They grow out of the shaft.
      const [x, y] = barb.getAttribute("d").match(/\d+/g);
      barb.style.transformOrigin = `${x}px ${y}px`;
    }

    const finish = flies => {
      root.classList.remove("waiting");
      root.classList.add("opening", "lettered");
      open(performance.now());
      setTimeout(() => { sheet.remove(); root.classList.remove("opening"); }, flies ? 1300 : 0);
    };
    let inked = 0;
    const pen = setInterval(() => {
      const now = performance.now(), ready = listed && arrived === files || now > LONGEST;
      if (ready && now - began < SOON) { clearInterval(pen); return finish(false); }
      const goal = ready ? barbs.length : Math.min(barbs.length - 1, barbs.length * arrived / files);
      for (let n = ready ? 3 : 1; n && inked < goal; n--) barbs[inked++].classList.add("inked");
      if (ready && inked === barbs.length) { clearInterval(pen); setTimeout(finish, calm ? 0 : 320, !calm); }
    }, 30);
  };

  root.classList.add("waiting");
  document.addEventListener("DOMContentLoaded", () => { draw(); list(); });
  return { wait, opened };
})();
