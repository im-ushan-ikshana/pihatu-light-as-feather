// Plays each demonstration on the troubleshooting page once, when it comes into view.
// Optional: without this script they show their last picture. No data is stored or transmitted.
"use strict";

(() => {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const coming = new IntersectionObserver(entries => {
    for (const { isIntersecting, target } of entries) {
      if (!isIntersecting) continue;
      target.closest("figure").classList.add("play");
      coming.unobserve(target);
    }
  }, { threshold: 0.6 });

  for (const figure of document.querySelectorAll(".demo, .shot")) {
    figure.classList.add("ready");
    coming.observe(figure.firstElementChild);
    const again = figure.querySelector("button");
    if (!again) continue;
    again.hidden = false;
    again.addEventListener("click", () => {
      figure.classList.remove("ready", "play");
      void figure.offsetWidth; // makes the browser notice, so that it starts over
      figure.classList.add("ready", "play");
    });
  }
})();
