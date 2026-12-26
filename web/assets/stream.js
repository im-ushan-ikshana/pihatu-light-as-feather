// Colours on touch screens, and the stream at the end of each page: a click makes ripples and
// startles the koi.
// Optional: without this script the links work the same. No data is stored or transmitted.
"use strict";

// On touch screens, a tap is what pointing is elsewhere: it colours a drawing, until the next one.
document.addEventListener("pointerdown", event => {
  if (event.pointerType !== "touch") return;
  for (const art of document.querySelectorAll(".touched")) art.classList.remove("touched");
  event.target.closest(".scenery, .hero, .ground, .onward a")?.classList.add("touched");
}, { passive: true });

(() => {
  const stream = document.querySelector(".stream"), links = stream?.closest("nav");
  if (!links || matchMedia("(prefers-reduced-motion: reduce)").matches) return;

  const ripple = (x, y) => {
    const box = stream.getBoundingClientRect();
    // On the water, but below the plants: in the ink drawing and in the coloured one
    for (const plants of stream.querySelectorAll(".lotus")) {
      const rings = document.createElement("div");
      rings.className = "ripple";
      rings.style.left = `${x - box.left}px`;
      rings.style.top = `${y - box.top}px`;
      for (let i = 0; i < 4; i++) rings.append(document.createElement("i"));
      plants.before(rings);
      setTimeout(() => rings.remove(), 2600);
    }
  };

  // The koi dart off, and calm down again.
  let calm = 0;
  const startle = () => {
    clearInterval(calm);
    const swimming = [...stream.querySelectorAll(".koi")].flatMap(koi => koi.getAnimations());
    let hurry = 1;
    calm = setInterval(() => {
      hurry = Math.max(0, hurry - 0.025);
      for (const move of swimming) move.playbackRate = 1 + hurry * hurry * (move.animationName === "swim" ? 11 : 2.2);
      if (!hurry) clearInterval(calm);
    }, 50);
  };

  links.addEventListener("pointerdown", event => {
    if (event.button) return;
    ripple(event.clientX, event.clientY);
    startle();
  });

  // Follow the link a moment later, so that the ripples can be seen.
  links.addEventListener("click", event => {
    const link = event.target.closest("a");
    if (!link || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    if (!event.detail) {
      // By keyboard
      const box = link.getBoundingClientRect();
      ripple(box.left + box.width / 2, box.top + box.height / 2);
      startle();
    }
    setTimeout(() => location.assign(link.href), 750);
  });
})();
