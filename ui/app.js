// Draws frames the Rust swim loop sends. There is no local animation clock:
// pause stops the events, and the last bitmap stays on the canvas.
//
// The cutout is assumed to face right (head on the right). Wave samples are
// tail-first and come from fishbowl-core. This file only paints them.

const WAVE_GAIN = 0.07;

const canvas = document.getElementById("tank");
const ctx = canvas.getContext("2d");

let sprite = null;
let spriteRevision = -1;
let pending = null;

window.addEventListener("contextmenu", (event) => event.preventDefault());
window.addEventListener("dragover", (event) => event.preventDefault());
window.addEventListener("drop", (event) => event.preventDefault());

function rememberSprite(payload) {
  if (!payload || !payload.dataUrl) return;
  const image = new Image();
  image.onload = () => {
    sprite = image;
    spriteRevision = payload.revision;
    if (pending) paint(pending);
  };
  image.src = payload.dataUrl;
}

function whenReady(attempt) {
  const tauri = window.__TAURI__;
  const api = tauri && tauri.event;
  if (api && typeof api.listen === "function") {
    api.listen("fishbowl-sprite", (event) => rememberSprite(event.payload));
    api.listen("fishbowl-frame", (event) => {
      pending = event.payload;
      paint(pending);
    });
    if (tauri.core && typeof tauri.core.invoke === "function") {
      tauri.core.invoke("bootstrap").then((boot) => {
        if (!boot) return;
        rememberSprite(boot.sprite);
        pending = boot.frame;
        paint(pending);
      }).catch(() => {});
    }
    return;
  }
  if (attempt < 40) {
    setTimeout(() => whenReady(attempt + 1), 50);
  }
}

function paint(frame) {
  if (!frame) return;
  const width = Math.max(1, Math.round(frame.boundsWidth || 0));
  const height = Math.max(1, Math.round(frame.boundsHeight || 0));
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
  }
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  const fish = frame.fish;
  if (!fish || !sprite || spriteRevision !== fish.revision) return;
  paintFish(fish);
}

function paintFish(fish) {
  const wave = fish.wave || [];
  if (wave.length < 2) return;
  const displayWidth = fish.displayWidth;
  const displayHeight = fish.displayHeight;
  ctx.save();
  ctx.imageSmoothingEnabled = true;
  ctx.translate(fish.x, fish.y);
  if (!fish.facingRight) ctx.scale(-1, 1);
  const left = -displayWidth / 2;
  const top = -displayHeight / 2;
  const columns = Math.max(1, Math.round(displayWidth));
  const last = wave.length - 1;
  for (let column = 0; column < columns; column++) {
    const along = columns === 1 ? 0 : column / (columns - 1);
    const position = along * last;
    const index = Math.floor(position);
    const next = Math.min(last, index + 1);
    const mix = position - index;
    const sample = wave[index] * (1 - mix) + wave[next] * mix;
    const dy = sample * displayHeight * WAVE_GAIN;
    const sourceWidth = sprite.width / columns;
    ctx.drawImage(
      sprite,
      column * sourceWidth,
      0,
      sourceWidth,
      sprite.height,
      left + column,
      top + dy,
      2,
      displayHeight
    );
  }
  ctx.restore();
}

whenReady(0);
