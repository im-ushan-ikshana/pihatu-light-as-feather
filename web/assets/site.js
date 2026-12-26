// Typing demo, opening and scroll animation of the Pihatu website. Both are optional enhancements.
// No data is stored or transmitted.
"use strict";

const calm = matchMedia("(prefers-reduced-motion: reduce)");

/* ---- Typing demo ---- */
loadedPihatu.then(pihatu => {
  const input = document.getElementById("latin"), output = document.getElementById("sinhala");
  const count = document.getElementById("count");
  let demo = !calm.matches, typed = false;
  const show = () => {
    const [text, removed] = pihatu.clean(input.value);
    if (removed) input.value = text;
    showSinhala(output, pihatu.convert(text));
    // Shown only while the user types.
    const left = input.maxLength - text.length;
    count.hidden = !typed || !text;
    count.textContent = left ? `${left} left` : "Page full";
    count.classList.toggle("full", !left);
  };

  input.addEventListener("focus", () => { if (demo) { demo = false; input.value = ""; } show(); });
  input.addEventListener("input", () => { demo = false; typed = true; show(); });
  show();

  // Automatic demo until the user focuses the input.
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
      // Pause while the demo is not visible.
      do await pause(2600); while (demo && (document.hidden || output.getBoundingClientRect().bottom < 0));
    }
  })();
}).catch(() => { /* Keep the static example. */ });

/* ---- Feather animation ----
   Two image sequences: "fall" follows the scroll position until the feather is hidden behind the
   Studio screenshot. "land" continues from there and ends on the keyboard. */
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

  /* Positions in page coordinates. Stops of the fall are viewport coordinates. */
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
    // Layout size without the zoom transform, which `getBoundingClientRect` would include.
    const picture = { x: floor.x + scene.offsetLeft, y: floor.y + scene.offsetTop, w: scene.offsetWidth, h: scene.offsetHeight };
    const to = floor.y + floor.h - height * 1.04;
    way = { origin, picture, to };
    if (narrow.matches) {
      // Narrow layout: enter from the right, below the text.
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

  /* ---- Opening ----
     A crane flies up from behind the rock and passes by. It loses a feather, which falls out of
     the picture into its place in the layout. Afterwards the scroll position takes over. */
  const wings = $(".crane"), FLIGHT = 5600, LOST = 0.6, DOWN = 4400, BEAT = 820, POSES = 20;
  let crane = null, began = 0, lost = null, posed = -1;
  // Position and size, relative to a frame in the sky: [part of the time, x, y, size]
  const course = [[-0.2, -0.60, 0.46, 0.03], [0, -0.48, 0.38, 0.06], [0.3, -0.36, 0.18, 0.18], [0.62, 0.04, -0.14, 0.52], [1, 1.10, -0.80, 1.25], [1.2, 1.7, -1.15, 1.8]];
  const along = (t, axis) => {
    let i = 1;
    while (i < course.length - 3 && t > course[i + 1][0]) i++;
    const [p, a, b, q] = [-1, 0, 1, 2].map(n => axis === 3 ? Math.log(course[i + n][3]) : course[i + n][axis]);
    const k = clamp((t - course[i][0]) / (course[i + 1][0] - course[i][0]));
    const value = 0.5 * (2 * a + (b - p) * k + (2 * p - 5 * a + 4 * b - q) * k * k + (3 * a - p - 3 * b + q) * k * k * k);
    return axis === 3 ? Math.exp(value) : value;
  };
  const fly = time => {
    began ||= time;
    const t = (time - began) / FLIGHT;
    const place = narrow.matches ? stops[0] : { x: width * 0.83, y: height * 0.35, size: Math.min(width * 0.38, height * 0.66, 704) };
    if (t >= 1) { crane = null; wings.style.visibility = "hidden"; return; }
    const at = t => ({ x: place.x + along(t, 1) * place.size, y: place.y + along(t, 2) * place.size, size: along(t, 3) * place.size });
    const here = at(t), next = at(t + 0.02);
    // It beats its wings more slowly while it glides past.
    const pose = Math.floor((time - began) / BEAT % 1 * POSES);
    if (pose !== posed) {
      posed = pose;
      const { width: w, height: h } = wings, brush = wings.getContext("2d");
      brush.clearRect(0, 0, w, h);
      brush.drawImage(crane, pose * w, 0, w, h, 0, 0, w, h);
    }
    const lift = Math.sin((time - began) / BEAT * 2 * Math.PI + 1.2) * here.size * 0.03;
    const climb = Math.atan2(next.y - here.y, next.x - here.x) * 0.55;
    wings.style.visibility = "visible";
    wings.style.opacity = Math.min(1, t * 9);
    wings.style.transform = `translate3d(${here.x}px, ${here.y + lift}px, 0) rotate(${climb}rad) scale(${here.size / 100}) translate(-50%, -50%)`;
    if (!lost && t >= LOST) lost = { time, x: here.x - here.size * 0.16, y: here.y - here.size * 0.04, size: here.size * 0.2 };
  };

  // Where the pointer is: the feather gets its colours when somebody points at it.
  let pointer = null;
  for (const kind of ["pointermove", "pointerdown"]) addEventListener(kind, event => { pointer = event; }, { passive: true });

  /* ---- Fall ---- */
  let falling = null, shown = -1;
  const fallTo = (now, time, speed) => {
    const small = narrow.matches;
    const over = small ? now > stops[0].y + stops[0].size : now >= stops[stops.length - 1].scroll;
    const waiting = began && !lost;
    fall.style.opacity = over || waiting ? 0 : 1;
    if (over) return;

    let i = 0;
    while (i < stops.length - 2 && now > stops[i + 1].scroll) i++;
    const a = stops[i], b = stops[small ? i : i + 1];
    // It stays for a while, and crosses the page between two sections.
    // From its first place it makes way for the headline that comes up.
    const part = (now - a.scroll) / Math.max(1, b.scroll - a.scroll);
    const k = small ? 0 : smooth(i ? (part - 0.26) / 0.74 : part * 1.75);
    // The last stop is fixed to the screenshot, which scrolls with the page.
    const end = b.page ? { x: b.page.x, y: b.page.y - scrollY } : b;
    const whole = mix(a.size, b.size, k), still = b.page ? 1 - k : 1;

    const sway = Math.sin(time / 1900), breath = Math.sin(time / 2700 + 1);
    // After the crane has lost it: 0 up in the air, 1 in its place.
    const down = lost ? clamp((time - lost.time) / DOWN) : 1, left = Math.pow(1 - down, 1.6);
    const turn = now / height * (small ? 26 : 17) + (sway + 1) * 1.6 - left * 58;
    const size = lost ? lost.size * Math.pow(whole / lost.size, 1 - left) : whole;
    const frame = ((Math.round(turn) % FRAMES) + FRAMES) % FRAMES;
    if (frame !== shown) {
      shown = frame;
      const side = feather.canvas.width;
      feather.clearRect(0, 0, side, side);
      feather.drawImage(falling[frame], 0, 0, side, side);
      // Shadow: the same frame, downscaled and tinted.
      shade.globalCompositeOperation = "source-over";
      shade.clearRect(0, 0, 320, 320);
      shade.drawImage(falling[frame], 0, 0, 320, 320);
      shade.globalCompositeOperation = "source-in";
      shade.fillStyle = "#2a0312";
      shade.fillRect(0, 0, 320, 320);
    }
    const swing = small ? 0 : Math.sin(now / height * 2.6) * width * 0.02 * still;
    let x = mix(a.x, end.x, k) + swing + sway * size * 0.012;
    let y = (small ? a.y - scrollY : mix(a.y, end.y, k)) + breath * size * 0.016;
    if (left) {
      // It rocks from side to side on its way down.
      const rock = Math.sin(down * 11) * left;
      x = mix(x, lost.x, left) + rock * whole * 0.16;
      y = mix(y, lost.y - scrollY, left) - Math.abs(rock) * whole * 0.05;
    }
    fall.classList.toggle("near", !!pointer && Math.hypot(pointer.clientX - x, pointer.clientY - y) < size * 0.36);
    const tilt = sway * 2.2 + Math.max(-16, Math.min(16, speed / 160));
    fall.style.transform = `translate3d(${x - 50}px, ${y - 50}px, 0) scale(${size / 100}) rotate(${tilt}deg)`;
    // No shadow up in the air: only once it is out of the picture, above the page.
    shade.canvas.style.opacity = small ? 0 : 0.3 * smooth((down - 0.74) / 0.26);
    shade.canvas.style.transform = `translate(${3 + breath}px, ${9 + breath * 1.5}px)`;
  };

  /* ---- Landing ---- */
  let landing = null, drawn = -1, darkness = -1;
  const landTo = (now, time) => {
    const u = clamp((now - way.from) / (way.to - way.from));
    // Slow zoom that ends before the feather touches down.
    const zoom = 1 + 0.10 * (1 - smooth(u / 0.95));
    scene.style.transform = `scale(${zoom})`;
    land.classList.toggle("landing", u < 1);
    // Cross-fade the last frame into the high-resolution image at the same position.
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
    // Rendered position in the scene.
    const inScene = (px, py) => ({
      x: picture.x + picture.w / 2 + (px - 0.5) * picture.w * zoom,
      y: picture.y + picture.h * 0.8 + (py * picture.w - picture.h * 0.8) * zoom,
    });
    const real = inScene(mix(a[0], b[0], part), mix(a[1], b[1], part));
    // Layout path around the text, blended into the rendered position.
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

  /* ---- Animation loop ---- */
  let now = scrollY, speed = 0, last = 0;
  const step = time => {
    requestAnimationFrame(step);
    const dt = Math.min(0.05, (time - last) / 1000 || 0.016), before = now;
    last = time;
    // Damped scrolling.
    now += (scrollY - now) * (1 - Math.exp(-dt * 5.5));
    if (Math.abs(scrollY - now) < 0.3) now = scrollY;
    speed += ((now - before) / dt - speed) * (1 - Math.exp(-dt * 4));
    if (crane) fly(time);
    fallTo(now, time, speed);
    if (landing) landTo(now, time);
  };

  // If an image fails to load, the static images remain visible.
  const size = narrow.matches ? "small-" : "";
  const loadFall = async () => {
    // The opening is for those who are at the top, and only if it is ready in time.
    const flight = scrollY < 60 ? fetchAll(["scenery/crane"]).catch(() => null) : null;
    const images = await fetchAll(numbered(`fall/${size}`));
    crane = (await flight)?.[0] ?? null;
    if (performance.now() > 2500 || scrollY > 60) crane = null;
    feather.canvas.width = feather.canvas.height = images[0].naturalWidth;
    falling = images;
    measure();
    root.classList.add("falling");
    requestAnimationFrame(step);
  };
  const loadLanding = async () => {
    const [images, shades] = await Promise.all([fetchAll(numbered(`land/${size}`)), fetchAll(numbered("land/shade-"))]);
    // Do not start if the resting feather is already visible.
    if (!falling || ground.getBoundingClientRect().top < innerHeight * 0.8) return;
    drop.canvas.width = Math.max(...images.map(image => image.naturalWidth));
    drop.canvas.height = Math.max(...images.map(image => image.naturalHeight));
    landing = { feather: images, shade: shades };
  };
  const start = () => {
    const falls = loadFall().catch(() => {});
    if (typeof PIHATU_LANDING !== "object") return;
    // Load the landing sequence on demand.
    const near = new IntersectionObserver(entries => {
      if (!entries.some(entry => entry.isIntersecting)) return;
      near.disconnect();
      falls.then(loadLanding).catch(() => {});
    }, { rootMargin: "150% 0px" });
    near.observe($(".studio"));
  };
  const again = () => { if (falling) measure(); };
  addEventListener("resize", again);
  // Late images and fonts change the layout.
  new ResizeObserver(again).observe(document.body);
  if (document.readyState === "complete") start(); else addEventListener("load", start);
})();
