// Renders the 3D button (public/models/button.glb) into a canvas and animates the cap.
// Bundled with three.js into ../button3d.js (npm run build), which Rust imports via wasm-bindgen.
import {
  ACESFilmicToneMapping,
  DirectionalLight,
  PerspectiveCamera,
  PMREMGenerator,
  Scene,
  SRGBColorSpace,
  WebGLRenderer,
} from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';

const TRAVEL_M = 0.004; // how far the cap sinks, metres
const DOWN_MS = 35;
const UP_MS = 140;

export class ButtonView {
  constructor(canvas, modelUrl) {
    this.canvas = canvas;
    this.renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true });
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.toneMapping = ACESFilmicToneMapping;
    this.renderer.outputColorSpace = SRGBColorSpace;

    this.scene = new Scene();
    const pmrem = new PMREMGenerator(this.renderer);
    this.scene.environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    pmrem.dispose();
    this.scene.environmentIntensity = 0.45;
    const key = new DirectionalLight(0xffffff, 0.9);
    key.position.set(0.05, 0.12, 0.08);
    this.scene.add(key);

    this.camera = new PerspectiveCamera(30, 1, 0.01, 1);
    this.camera.position.set(0, 0.105, 0.1);
    this.camera.lookAt(0, 0.003, 0);

    this.cap = null;
    this.capRestY = 0;
    this.active = false;
    this.tapStart = -Infinity;
    this.wasAnimating = false;
    this.dirty = true;
    this.alive = true;

    new GLTFLoader().load(modelUrl, (gltf) => {
      if (!this.alive) return;
      this.scene.add(gltf.scene);
      this.cap = gltf.scene.getObjectByName('ButtonCap');
      this.capRestY = this.cap.position.y;
      this.cap.material.emissive.setRGB(1, 0.1, 0.05);
      this.applyActive();
      canvas.dataset.ready = '';
    });

    this.resizeObserver = new ResizeObserver(() => this.resize());
    this.resizeObserver.observe(canvas);
    this.frame = this.frame.bind(this);
    requestAnimationFrame(this.frame);
  }

  resize() {
    const w = this.canvas.clientWidth;
    const h = this.canvas.clientHeight;
    if (!w || !h) return;
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    this.dirty = true;
  }

  /** Play one press: the cap sinks and springs back. */
  tap() {
    this.tapStart = performance.now();
  }

  /** Glow while a round is being timed. */
  setActive(on) {
    this.active = on;
    this.applyActive();
  }

  applyActive() {
    if (this.cap) this.cap.material.emissiveIntensity = this.active ? 1.4 : 0;
    this.dirty = true;
  }

  frame(now) {
    if (!this.alive) return;
    requestAnimationFrame(this.frame);
    const t = now - this.tapStart;
    const animating = t >= 0 && t < DOWN_MS + UP_MS;
    if (!animating && !this.wasAnimating && !this.dirty) return;
    if (this.cap) {
      let depth = 0;
      if (animating) {
        depth = t < DOWN_MS ? t / DOWN_MS : 1 - easeOutBack((t - DOWN_MS) / UP_MS);
      }
      this.cap.position.y = this.capRestY - TRAVEL_M * depth;
    }
    this.renderer.render(this.scene, this.camera);
    this.wasAnimating = animating;
    this.dirty = false;
  }

  dispose() {
    this.alive = false;
    this.resizeObserver.disconnect();
    this.renderer.dispose();
  }
}

function easeOutBack(x) {
  const c1 = 1.70158;
  const c3 = c1 + 1;
  return 1 + c3 * Math.pow(x - 1, 3) + c1 * Math.pow(x - 1, 2);
}
