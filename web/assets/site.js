// Two things happen here: the box in which one can try Pihatu, and the feather that falls as one
// reads on. The page is complete without either. Nothing is stored, and nothing is sent.
"use strict";

const calm = matchMedia("(prefers-reduced-motion: reduce)");

/* ---- The keyboard itself: Pihatu's engine, from the same source as the one for Windows ---- */
(() => {
  const input = document.getElementById("latin");
  const output = document.getElementById("sinhala");
  if (!input || typeof PIHATU_ENGINE !== "string" || !window.WebAssembly) return;

  const code = Uint8Array.from(atob(PIHATU_ENGINE), c => c.charCodeAt(0));
  WebAssembly.instantiate(code, {}).then(({ instance }) => {
    const pihatu = instance.exports;
    const engine = pihatu.pihatu_new();
    // See include/pihatu.h: two texts of this size, one after the other.
    const SIZE = 289;
    const answer = pihatu.memory.grow(1) * 65536;
    const read = at => {
      const bytes = new Uint8Array(pihatu.memory.buffer, at, SIZE);
      return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
    };

    /** What is finished, and the word that is not yet. */
    const type = keys => {
      let done = "";
      pihatu.pihatu_reset(engine);
      for (const key of keys) {
        const point = key.codePointAt(0);
        const used = point < 128 && pihatu.pihatu_process_key(engine, point, 0, answer);
        if (point >= 128) pihatu.pihatu_flush(engine, answer);
        done += read(answer) + (used ? "" : key);
      }
      const word = keys.length ? read(answer + SIZE) : "";
      pihatu.pihatu_output_clear(answer);
      return [done, word];
    };
    const show = () => {
      const [done, word] = type(input.value);
      const underlined = document.createElement("u");
      underlined.textContent = word;
      output.replaceChildren(done, underlined);
    };

    let demo = !calm.matches;
    const taken = () => { if (demo) { demo = false; input.value = ""; } show(); };
    input.addEventListener("focus", taken);
    input.addEventListener("input", () => { demo = false; show(); });
    show();

    // Until someone takes over, it types by itself.
    const lines = ["shrii laxkaa", "mata sixhala puluvan", "oyaata kohomadha"];
    const pause = ms => new Promise(done => setTimeout(done, ms));
    (async () => {
      await pause(2600);
      for (let i = 0; demo; i = (i + 1) % lines.length) {
        const line = lines[i];
        for (let n = 0; n <= line.length && demo; n++) {
          input.value = line.slice(0, n);
          show();
          await pause(n ? 85 + Math.random() * 90 : 350);
        }
        // Not while nobody is looking.
        do await pause(2600); while (demo && (document.hidden || output.getBoundingClientRect().bottom < 0));
      }
    })();
  }).catch(() => { /* The example that is there already stays. */ });
})();

/* ---- The feather ----
   It falls past the page, turning, and drifts behind the window of Studio. What comes out below
   that is the same feather in other pictures, taken as it comes down on the keyboard, together
   with the shadow it casts there. The change happens where nobody can see it. */
(() => {
  const fall = document.querySelector(".fall");
  if (!fall || calm.matches || navigator.connection?.saveData) return;
  const FRAMES = 40;
  const $ = selector => document.querySelector(selector);
  const feather = $(".fall .feather").getContext("2d"), shade = $(".fall .shade").getContext("2d");
  const drop = $(".drop canvas").getContext("2d"), cast = $(".cast").getContext("2d");
  const slot = $(".hero .slot"), screens = document.querySelectorAll(".screens img");
  const land = $(".land"), ground = $(".ground"), scene = $(".scene"), rest = $(".rest"), root = document.documentElement;
  const sections = [...document.querySelectorAll("[data-feather]")];
  const narrow = matchMedia("(max-width: 56rem)");

  const clamp = k => Math.min(1, Math.max(0, k));
  const smooth = k => (k = clamp(k), k * k * (3 - 2 * k));
  const mix = (a, b, k) => a + (b - a) * k;
  const fetchAll = (names) => Promise.all(names.map(async name => {
    const image = new Image();
    image.src = `assets/images/${name}.webp`;
    await image.decode();
    return image;
  }));
  const numbered = folder => Array.from({ length: FRAMES }, (_, i) => folder + String(i).padStart(2, "0"));

  /* Where things are. All of it in pixels from the top of the page, but for the stops of the
     fall, which are places in the window. */
  let width = 1, height = 1, stops = [], way = null;
  const measure = () => {
    width = root.clientWidth;
    height = innerHeight;
    const page = element => {
      const box = element.getBoundingClientRect();
      return { x: box.left, y: box.top + scrollY, w: box.width, h: box.height };
    };
    const first = page(slot);
    stops = sections.map((section, i) => {
      if (i === 0) return { scroll: 0, x: first.x + first.w / 2, y: first.y + first.h / 2, size: first.w };
      const [x, y, size] = section.dataset.feather.split(" ").map(Number), at = page(section);
      return { scroll: at.y + Math.min(at.h, height * 1.15) / 2 - height / 2, x: x / 100 * width, y: y / 100 * height, size: size / 100 * Math.min(width * 0.72, height * 1.25) };
    });

    const origin = page(land), floor = page(ground);
    // The scene without the camera's movement, which `getBoundingClientRect` would include.
    const picture = { x: floor.x + scene.offsetLeft, y: floor.y + scene.offsetTop, w: scene.offsetWidth, h: scene.offsetHeight };
    const to = floor.y + floor.h - height * 1.04;
    way = { origin, picture, to };
    if (narrow.matches) {
      // There is no room beside the text, so it comes in from the side, below it.
      way.from = floor.y - height * 0.5;
      way.start = { x: width * 1.3, y: floor.y + floor.h * 0.1, k: 0.6 };
      way.by = { x: width, y: floor.y + floor.h * 0.3 };
    } else {
      const cover = page(screens[1]), last = stops[stops.length - 1];
      way.from = cover.y + cover.h - height * 0.72;
      way.start = { x: cover.x + cover.w / 2, y: cover.y + cover.h * 0.5, k: Math.min(0.75, last.size * 1.25 / picture.w) };
      way.by = { x: width * (width < 1300 ? 1.12 : 1.04), y: mix(origin.y, floor.y + floor.h, 0.42) };
      stops.push({ scroll: way.from, page: way.start, size: last.size });
    }
    way.to = Math.max(to, way.from + 240);
  };

  /* ---- Falling ---- */
  let falling = null, shown = -1;
  const fallTo = (now, time, speed) => {
    const small = narrow.matches;
    const over = small ? now > stops[0].y + stops[0].size : now >= stops[stops.length - 1].scroll;
    fall.style.opacity = over ? 0 : 1;
    if (over) return;

    let i = 0;
    while (i < stops.length - 2 && now > stops[i + 1].scroll) i++;
    const a = stops[i], b = stops[small ? i : i + 1];
    const k = small ? 0 : smooth((now - a.scroll) / Math.max(1, b.scroll - a.scroll));
    // The last stop is behind the window, and goes along with it.
    const end = b.page ? { x: b.page.x, y: b.page.y - scrollY } : b;
    const size = mix(a.size, b.size, k), still = b.page ? 1 - k : 1;

    const sway = Math.sin(time / 1900), breath = Math.sin(time / 2700 + 1);
    const turn = now / height * (small ? 26 : 17) + (sway + 1) * 1.6;
    const frame = ((Math.round(turn) % FRAMES) + FRAMES) % FRAMES;
    if (frame !== shown) {
      shown = frame;
      const side = feather.canvas.width;
      feather.clearRect(0, 0, side, side);
      feather.drawImage(falling[frame], 0, 0, side, side);
      // Its shadow is the same picture, small, in one dark colour.
      shade.globalCompositeOperation = "source-over";
      shade.clearRect(0, 0, 100, 100);
      shade.drawImage(falling[frame], 0, 0, 100, 100);
      shade.globalCompositeOperation = "source-in";
      shade.fillStyle = "#2a0312";
      shade.fillRect(0, 0, 100, 100);
    }
    const swing = small ? 0 : Math.sin(now / height * 2.6) * width * 0.02 * still;
    const x = mix(a.x, end.x, k) + swing + sway * size * 0.012;
    const y = (small ? a.y - scrollY : mix(a.y, end.y, k)) + breath * size * 0.016;
    const tilt = sway * 2.2 + Math.max(-16, Math.min(16, speed / 160));
    fall.style.transform = `translate3d(${x - 50}px, ${y - 50}px, 0) scale(${size / 100}) rotate(${tilt}deg)`;
    shade.canvas.style.transform = `translate(${3 + breath}px, ${9 + breath * 1.5}px)`;
  };

  /* ---- Coming down on the keyboard ---- */
  let landing = null, drawn = -1, darkness = -1;
  const landTo = (now, time) => {
    const u = clamp((now - way.from) / (way.to - way.from));
    // The camera draws nearer while it comes down, and is still when it lies there.
    const zoom = 1 + 0.10 * (1 - smooth(u / 0.95));
    scene.style.transform = `scale(${zoom})`;
    land.classList.toggle("landing", u < 1);
    // In the very last bit of the way it hardly moves any more. The finest picture appears below
    // the one in the air, together with its shadow, and then the one in the air fades.
    const lies = smooth((u - 0.965) / 0.02), gone = smooth((u - 0.985) / 0.015);
    rest.style.opacity = lies;
    if (u >= 1 || u <= 0) {
      if (darkness !== 0) cast.clearRect(0, 0, 480, 300);
      darkness = 0;
      drop.canvas.style.opacity = 0;
      return;
    }

    const at = u * (FRAMES - 1), i = Math.min(FRAMES - 2, Math.floor(at)), part = at - i;
    const [a, b] = [PIHATU_LANDING[i], PIHATU_LANDING[i + 1]];
    const { picture, start, by, origin } = way;
    // Where it is in the scene ...
    const inScene = (px, py) => ({
      x: picture.x + picture.w / 2 + (px - 0.5) * picture.w * zoom,
      y: picture.y + picture.h * 0.8 + (py * picture.w - picture.h * 0.8) * zoom,
    });
    const real = inScene(mix(a[0], b[0], part), mix(a[1], b[1], part));
    // ... and on its way there, around the text. From nine tenths on, the two are the same.
    const goal = inScene(PIHATU_LANDING[FRAMES - 1][0], PIHATU_LANDING[FRAMES - 1][1]);
    const curve = axis => mix(mix(start[axis], by[axis], u), mix(by[axis], goal[axis], u), u);
    const there = smooth((u - 0.45) / 0.45), left = 1 - u;
    const sway = Math.sin(time / 1700), breath = Math.sin(time / 2300 + 2);
    const size = picture.w * zoom * mix(start.k, 1, smooth((u - 0.14) / 0.76));
    const x = mix(curve("x"), real.x, there) - origin.x + sway * left * 14;
    const y = mix(curve("y"), real.y, there) - origin.y + breath * left * 12;

    const nearest = Math.round(at), [px, py, fx, fy, fw] = PIHATU_LANDING[nearest], image = landing.feather[nearest];
    if (nearest !== drawn) {
      drawn = nearest;
      drop.clearRect(0, 0, drop.canvas.width, drop.canvas.height);
      drop.drawImage(image, 0, 0);
    }
    const scale = size * fw / image.naturalWidth;
    drop.canvas.style.opacity = 1 - gone;
    drop.canvas.style.transform = `translate3d(${x}px, ${y}px, 0) rotate(${sway * left * 4}deg) scale(${scale}) translate(${(fx - px) / fw * image.naturalWidth}px, ${(fy - py) / fw * image.naturalWidth}px)`;

    const strength = there * (1 - lies), dark = at + strength;
    if (dark !== darkness) {
      darkness = dark;
      cast.clearRect(0, 0, 480, 300);
      cast.globalAlpha = strength * (1 - part);
      cast.drawImage(landing.shade[i], 0, 0, 480, 300);
      cast.globalAlpha = strength * part;
      cast.drawImage(landing.shade[i + 1], 0, 0, 480, 300);
    }
  };

  /* ---- Both ---- */
  let now = scrollY, speed = 0, last = 0;
  const step = time => {
    requestAnimationFrame(step);
    const dt = Math.min(0.05, (time - last) / 1000 || 0.016), before = now;
    last = time;
    // It has next to no weight: it follows, late and softly.
    now += (scrollY - now) * (1 - Math.exp(-dt * 5.5));
    if (Math.abs(scrollY - now) < 0.3) now = scrollY;
    speed += ((now - before) / dt - speed) * (1 - Math.exp(-dt * 4));
    fallTo(now, time, speed);
    if (landing) landTo(now, time);
  };

  // Should a picture fail to arrive, the ones that are there already stay as they are.
  const size = narrow.matches ? "small-" : "";
  const loadFall = async () => {
    const images = await fetchAll(numbered(`fall/${size}`));
    feather.canvas.width = feather.canvas.height = images[0].naturalWidth;
    falling = images;
    measure();
    root.classList.add("falling");
    requestAnimationFrame(step);
  };
  const loadLanding = async () => {
    const [images, shades] = await Promise.all([fetchAll(numbered(`land/${size}`)), fetchAll(numbered("land/shade-"))]);
    // Not before one's eyes: if it already lies there in full view, it had better stay.
    if (!falling || ground.getBoundingClientRect().top < innerHeight * 0.8) return;
    drop.canvas.width = Math.max(...images.map(image => image.naturalWidth));
    drop.canvas.height = Math.max(...images.map(image => image.naturalHeight));
    landing = { feather: images, shade: shades };
  };
  const start = () => {
    const falls = loadFall().catch(() => {});
    if (typeof PIHATU_LANDING !== "object") return;
    // Only for those who get that far.
    const near = new IntersectionObserver(entries => {
      if (!entries.some(entry => entry.isIntersecting)) return;
      near.disconnect();
      falls.then(loadLanding).catch(() => {});
    }, { rootMargin: "150% 0px" });
    near.observe($(".studio"));
  };
  const again = () => { if (falling) measure(); };
  addEventListener("resize", again);
  // Pictures and fonts that arrive late move things about.
  new ResizeObserver(again).observe(document.body);
  if (document.readyState === "complete") start(); else addEventListener("load", start);
})();
