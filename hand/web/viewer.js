// WebGL2 viewer for the Rust/WASM hand-core engine.
// Renders the procedural hand + fretboard and exposes chord flipping + GLB export.
import init, { chord_count, chord_name, chord_shape, chord_placements_text, chord_labels_json, HandScene, chord_glb } from './pkg/hand_web.js';
import { isAvailable, resolvePick } from './picker.js';

const VS = `#version 300 es
layout(location=0) in vec3 a_pos;
layout(location=1) in vec3 a_normal;
uniform mat4 u_mvp;
uniform mat4 u_model;
out vec3 v_normal;
out vec3 v_world;
void main() {
  vec4 world = u_model * vec4(a_pos, 1.0);
  v_world = world.xyz;
  v_normal = mat3(u_model) * a_normal;
  gl_Position = u_mvp * vec4(a_pos, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_normal;
in vec3 v_world;
uniform vec4 u_color;
uniform vec3 u_lightDir;
uniform vec3 u_eye;
out vec4 outColor;
void main() {
  vec3 n = normalize(v_normal);
  vec3 l = normalize(u_lightDir);
  vec3 v = normalize(u_eye - v_world);
  float diff = max(dot(n, l), 0.0);
  float fill = max(dot(n, normalize(vec3(-0.5, 0.4, 0.2))), 0.0) * 0.35;
  float rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.18;
  float amb = 0.38;
  vec3 col = u_color.rgb * (amb + diff * 0.95 + fill) + vec3(1.0) * rim;
  outColor = vec4(col, u_color.a);
}`;

function mat4Identity() {
  return new Float32Array([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]);
}
function mat4Mul(a, b) {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) {
    for (let r = 0; r < 4; r++) {
      out[c*4+r] = a[0*4+r]*b[c*4+0] + a[1*4+r]*b[c*4+1] + a[2*4+r]*b[c*4+2] + a[3*4+r]*b[c*4+3];
    }
  }
  return out;
}
function mat4Perspective(fovy, aspect, near, far) {
  const f = 1 / Math.tan(fovy / 2);
  const nf = 1 / (near - far);
  return new Float32Array([
    f/aspect,0,0,0,
    0,f,0,0,
    0,0,(far+near)*nf,-1,
    0,0,(2*far*near)*nf,0
  ]);
}
function mat4LookAt(eye, center, up) {
  let zx = eye[0]-center[0], zy = eye[1]-center[1], zz = eye[2]-center[2];
  let zl = Math.hypot(zx,zy,zz); zx/=zl; zy/=zl; zz/=zl;
  let xx = up[1]*zz - up[2]*zy;
  let xy = up[2]*zx - up[0]*zz;
  let xz = up[0]*zy - up[1]*zx;
  let xl = Math.hypot(xx,xy,xz); xx/=xl; xy/=xl; xz/=xl;
  let yx = zy*xz - zz*xy, yy = zz*xx - zx*xz, yz = zx*xy - zy*xx;
  return new Float32Array([
    xx,yx,zx,0,
    xy,yy,zy,0,
    xz,yz,zz,0,
    -(xx*eye[0]+xy*eye[1]+xz*eye[2]),
    -(yx*eye[0]+yy*eye[1]+yz*eye[2]),
    -(zx*eye[0]+zy*eye[1]+zz*eye[2]),
    1
  ]);
}

function compile(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) || 'shader');
  return s;
}
function makeProgram(gl) {
  const p = gl.createProgram();
  gl.attachShader(p, compile(gl, gl.VERTEX_SHADER, VS));
  gl.attachShader(p, compile(gl, gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) || 'link');
  return p;
}

const LABEL_VS = `#version 300 es
layout(location=0) in vec2 a_corner;
uniform vec3 u_center;
uniform vec3 u_right;
uniform vec3 u_up;
uniform mat4 u_mvp;
out vec2 uv;
void main() {
  uv = a_corner * 0.5 + 0.5;
  vec3 world = u_center + u_right * (a_corner.x * 0.5) + u_up * (a_corner.y * 0.5);
  gl_Position = u_mvp * vec4(world, 1.0);
}`;

const LABEL_FS = `#version 300 es
precision highp float;
in vec2 uv;
uniform sampler2D u_tex;
out vec4 outColor;
void main() {
  vec4 c = texture(u_tex, uv);
  if (c.a < 0.05) discard;
  outColor = c;
}`;

function makeLabelProgram(gl) {
  return makeProgramSource(gl, LABEL_VS, LABEL_FS);
}
function makeProgramSource(gl, vsSrc, fsSrc) {
  const p = gl.createProgram();
  gl.attachShader(p, compile(gl, gl.VERTEX_SHADER, vsSrc));
  gl.attachShader(p, compile(gl, gl.FRAGMENT_SHADER, fsSrc));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) || 'link');
  return p;
}

const labelCache = new Map();
function labelTexture(gl, text, color, bold) {
  const key = `${text}|${color.map(c=>c.toFixed(2)).join(',')}|${bold}`;
  if (labelCache.has(key)) return labelCache.get(key);
  const c = document.createElement('canvas');
  c.width = 128; c.height = 128;
  const ctx = c.getContext('2d');
  ctx.clearRect(0, 0, 128, 128);
  ctx.font = `${bold ? '800' : '600'} ${text.length > 1 ? 70 : 92}px system-ui, sans-serif`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = `rgb(${color.map(v => Math.round(v * 255)).join(',')})`;
  ctx.fillText(text, 64, 66);
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  // Canvas row 0 is the top of the glyphs; GL texture v=0 is the bottom.
  // Without flipY the billboard renders every digit/marker upside down.
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, c);
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  labelCache.set(key, tex);
  return tex;
}

function makeMesh(gl, positions, normals, indices) {
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  const vbo = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
  gl.bufferData(gl.ARRAY_BUFFER, positions, gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
  const nbo = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, nbo);
  gl.bufferData(gl.ARRAY_BUFFER, normals, gl.STATIC_DRAW);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 0, 0);
  const ibo = gl.createBuffer();
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ibo);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
  gl.bindVertexArray(null);
  return { vao, count: indices.length };
}

function disposeMeshes(gl, meshes) {
  for (const m of meshes) gl.deleteVertexArray(m.vao);
}

async function main() {
  await init();
  const container = document.getElementById('scene');
  const canvas = document.createElement('canvas');
  canvas.style.display = 'block';
  canvas.style.width = '100%';
  canvas.style.height = '100%';
  container.appendChild(canvas);
  const gl = canvas.getContext('webgl2', { antialias: true });
  if (!gl) throw new Error('WebGL2 is not available in this browser.');

  const prog = makeProgram(gl);
  const labelProg = makeLabelProgram(gl);
  const labelLoc = {
    center: gl.getUniformLocation(labelProg, 'u_center'),
    right: gl.getUniformLocation(labelProg, 'u_right'),
    up: gl.getUniformLocation(labelProg, 'u_up'),
    mvp: gl.getUniformLocation(labelProg, 'u_mvp'),
    tex: gl.getUniformLocation(labelProg, 'u_tex'),
  };
  const labelVao = gl.createVertexArray();
  gl.bindVertexArray(labelVao);
  const quad = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, quad);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 1,-1, 1,1, -1,-1, 1,1, -1,1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.bindVertexArray(null);
  const loc = {
    mvp: gl.getUniformLocation(prog, 'u_mvp'),
    model: gl.getUniformLocation(prog, 'u_model'),
    color: gl.getUniformLocation(prog, 'u_color'),
    lightDir: gl.getUniformLocation(prog, 'u_lightDir'),
    eye: gl.getUniformLocation(prog, 'u_eye'),
  };

  let meshes = [];
  let labels = [];
  let current = 0;
  const total = chord_count();

  // Chord catalog (saveable format; also drives the picker).
  const catalogUrl = new URL('./chords.json', import.meta.url);
  let catalog = { chords: [] };
  try {
    const res = await fetch(catalogUrl);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    catalog = await res.json();
  } catch (err) {
    console.warn('Could not load chords.json; falling back to index-only view.', err);
  }
  const chords = Array.isArray(catalog.chords) ? catalog.chords : [];

  const byOrder = (order) => (a, b) => {
    const ia = order.indexOf(a), ib = order.indexOf(b);
    return (ia < 0 ? order.length : ia) - (ib < 0 ? order.length : ib);
  };
  const roots = [...new Set(chords.map(c => c.root))].sort(byOrder(
    ['C', 'Db', 'D', 'Eb', 'E', 'F', 'Gb', 'G', 'Ab', 'A', 'Bb', 'B']));
  const qualities = [...new Set(chords.map(c => c.quality))].sort(byOrder(
    ['major', 'minor', '7', 'm7', 'maj7']));
  const variants = [...new Set(chords.map(c => c.variant))].sort(byOrder(
    ['standard', 'mrp', 'e-barre', 'a-barre']));
  const variantLabel = id => ({
    standard: 'Standard', mrp: 'M/R/P', 'e-barre': 'E-shape', 'a-barre': 'A-shape',
  }[id] || id);
  let pick = { root: '', quality: '', variant: '' };

  function renderPicker() {
    const status = document.getElementById('pickerStatus');
    const makeGroup = (elId, values, key, labelOf) => {
      const el = document.getElementById(elId);
      el.innerHTML = '';
      for (const value of values) {
        const exists = isAvailable(chords, pick, key, value);
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'pick-btn' + (pick[key] === value ? ' active' : '');
        btn.textContent = labelOf(value);
        btn.disabled = !exists;
        btn.title = exists ? '' : 'No shape saved for this combination';
        btn.addEventListener('click', () => {
          const resolved = resolvePick(chords, { ...pick, [key]: value });
          pick = resolved.pick;
          status.textContent = resolved.chord ? '' : 'No shape saved for that combination yet.';
          if (resolved.chord) loadChord(resolved.chord.index);
          else renderPicker();
        });
        el.appendChild(btn);
      }
    };
    makeGroup('rootButtons', roots, 'root', r => r);
    makeGroup('qualityButtons', qualities, 'quality', q => q);
    makeGroup('variantButtons', variants, 'variant', variantLabel);
  }

  function syncPickerToIndex(index) {
    const c = chords.find(x => x.index === index);
    if (c) pick = { root: c.root, quality: c.quality, variant: c.variant };
    renderPicker();
  }

  function loadChord(index) {
    current = (index + total) % total;
    disposeMeshes(gl, meshes);
    meshes = [];
    const scene = new HandScene(current);
    const n = scene.mesh_count();
    for (let i = 0; i < n; i++) {
      const positions = new Float32Array(scene.mesh_positions(i));
      const normals = new Float32Array(scene.mesh_normals(i));
      const indices = new Uint32Array(scene.mesh_indices(i));
      const color = scene.mesh_color(i);
      meshes.push({ ...makeMesh(gl, positions, normals, indices), color });
    }
    scene.free();
    labels = JSON.parse(chord_labels_json(current));

    const name = chord_name(current);
    const shape = chord_shape(current);
    document.getElementById('chordLabel').textContent = name;
    const shapeEl = document.getElementById('chordShape');
    if (shapeEl) shapeEl.textContent = `(${shape})`;
    document.getElementById('chordCount').textContent = `${current + 1} / ${total}`;
    const text = chord_placements_text(current);
    document.getElementById('meta').innerHTML = `<strong>Fretted by:</strong> ${text} <span style="opacity:.75;margin-left:8px;">Format: <code>hand/web/chords.json</code> (v1)</span>`;
    syncPickerToIndex(current);
  }

  // Orbit controls
  let yaw = 0.7, pitch = 0.55, dist = 8.5;
  let target = [0.3, -0.2, 2.0];
  let dragging = false, panning = false, lastX = 0, lastY = 0;
  canvas.addEventListener('contextmenu', e => e.preventDefault());
  canvas.addEventListener('mousedown', e => { dragging = true; panning = e.button === 2; lastX = e.clientX; lastY = e.clientY; });
  window.addEventListener('mouseup', () => { dragging = false; panning = false; });
  window.addEventListener('mousemove', e => {
    if (!dragging) return;
    const dx = e.clientX - lastX, dy = e.clientY - lastY;
    lastX = e.clientX; lastY = e.clientY;
    if (panning) {
      const s = dist * 0.002;
      const cy = Math.cos(yaw), sy = Math.sin(yaw);
      target[0] -= dx * s * cy;
      target[2] += dx * s * sy;
      target[1] += dy * s;
    } else {
      yaw -= dx * 0.01;
      pitch = Math.max(-1.2, Math.min(1.3, pitch + dy * 0.01));
    }
  });
  canvas.addEventListener('wheel', e => { dist = Math.max(3, Math.min(20, dist + e.deltaY * 0.01)); e.preventDefault(); }, { passive: false });

  // Touch
  let touchMode = null, lastTouch = null, lastPinch = null;
  canvas.addEventListener('touchstart', e => {
    if (e.touches.length === 1) { touchMode = 'orbit'; lastTouch = {x:e.touches[0].clientX,y:e.touches[0].clientY}; }
    else if (e.touches.length === 2) { touchMode = 'pinch'; lastPinch = Math.hypot(e.touches[0].clientX-e.touches[1].clientX, e.touches[0].clientY-e.touches[1].clientY); }
  }, {passive:false});
  canvas.addEventListener('touchmove', e => {
    e.preventDefault();
    if (touchMode === 'orbit' && e.touches.length === 1 && lastTouch) {
      const dx = e.touches[0].clientX - lastTouch.x, dy = e.touches[0].clientY - lastTouch.y;
      lastTouch = {x:e.touches[0].clientX,y:e.touches[0].clientY};
      yaw -= dx * 0.01; pitch = Math.max(-1.2, Math.min(1.3, pitch + dy * 0.01));
    } else if (touchMode === 'pinch' && e.touches.length === 2) {
      const d = Math.hypot(e.touches[0].clientX-e.touches[1].clientX, e.touches[0].clientY-e.touches[1].clientY);
      if (lastPinch) dist = Math.max(3, Math.min(20, dist - (d-lastPinch)*0.02));
      lastPinch = d;
    }
  }, {passive:false});
  canvas.addEventListener('touchend', () => { touchMode = null; lastTouch = null; lastPinch = null; });

  function resize() {
    const w = Math.floor(container.clientWidth * Math.min(window.devicePixelRatio || 1, 2));
    const h = Math.floor(container.clientHeight * Math.min(window.devicePixelRatio || 1, 2));
    if (canvas.width === w && canvas.height === h) return;
    canvas.width = w;
    canvas.height = h;
    gl.viewport(0, 0, canvas.width, canvas.height);
  }
  window.addEventListener('resize', resize);
  resize();

  // Arrow keys cycle through the saved catalog (useful for quick review).
  window.addEventListener('keydown', (e) => {
    if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.isContentEditable)) return;
    if (e.key === 'ArrowLeft') { e.preventDefault(); loadChord(current - 1); }
    if (e.key === 'ArrowRight') { e.preventDefault(); loadChord(current + 1); }
  });

  document.getElementById('export-glb').addEventListener('click', () => {
    const bytes = chord_glb(current);
    const blob = new Blob([bytes], { type: 'model/gltf-binary' });
    const safe = chord_name(current).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = `${safe || 'chord'}.glb`;
    a.click();
    URL.revokeObjectURL(a.href);
  });

  gl.enable(gl.DEPTH_TEST);
  gl.clearColor(0.063, 0.078, 0.102, 1.0);

  loadChord(0);

  function frame() {
    resize();
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const aspect = canvas.width / Math.max(1, canvas.height);
    const proj = mat4Perspective(45 * Math.PI / 180, aspect, 0.1, 100);
    const cp = Math.cos(pitch), sp = Math.sin(pitch);
    const eye = [target[0] + dist * cp * Math.sin(yaw), target[1] + dist * sp, target[2] + dist * cp * Math.cos(yaw)];
    const view = mat4LookAt(eye, target, [0,1,0]);
    const mvp = mat4Mul(proj, view);
    const model = mat4Identity();

    gl.useProgram(prog);
    gl.uniformMatrix4fv(loc.mvp, false, mvp);
    gl.uniformMatrix4fv(loc.model, false, model);
    gl.uniform3f(loc.lightDir, 0.45, 0.85, 0.35);
    gl.uniform3f(loc.eye, eye[0], eye[1], eye[2]);

    for (const m of meshes) {
      gl.uniform4f(loc.color, m.color[0], m.color[1], m.color[2], m.color[3]);
      gl.bindVertexArray(m.vao);
      gl.drawElements(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0);
    }
    gl.bindVertexArray(null);

    // Billboard text labels (fret numbers, open/mute markers, finger numbers)
    gl.useProgram(labelProg);
    gl.uniformMatrix4fv(labelLoc.mvp, false, mvp);
    let rx = view[0], ry = view[4], rz = view[8]; // camera right in world
    let ux = view[1], uy = view[5], uz = view[9]; // camera up in world
    gl.bindVertexArray(labelVao);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(labelLoc.tex, 0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    for (const l of labels) {
      gl.uniform3f(labelLoc.center, l.pos[0], l.pos[1], l.pos[2]);
      gl.uniform3f(labelLoc.right, rx * l.scale, ry * l.scale, rz * l.scale);
      gl.uniform3f(labelLoc.up, ux * l.scale, uy * l.scale, uz * l.scale);
      const tex = labelTexture(gl, l.text, l.color, l.bold);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.drawArrays(gl.TRIANGLES, 0, 6);
    }
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(null);
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

main().catch((err) => {
  const el = document.getElementById('load-error');
  if (el) { el.style.display = 'block'; el.textContent = 'Could not render the 3D view.\n' + (err && err.message ? err.message : String(err)) + '\n\nOpen the browser console for details.'; }
  console.error(err);
});
