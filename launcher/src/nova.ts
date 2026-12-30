// ALUNA NATIVE screen: glass logo, stars and the entry sound. Everything stops while the game runs.
import './nova.css'
import { openNativeSettings } from './native-settings'
import { getCurrentWindow } from '@tauri-apps/api/window'

const markup = `<div class="nv-aurora"></div><canvas class="nv-sky"></canvas>
<div class="nv-bar" data-tauri-drag-region><button type="button" data-nv="min">—</button><button type="button" data-nv="close">✕</button></div>
<div class="nv-center">
  <div class="nv-ring"></div>
  <div class="nv-float"><canvas class="nv-glass" width="1056" height="340" aria-label="ALUNA"></canvas></div>
  <p class="nv-tag">NATIVE ENGINE</p>
  <div class="nv-buttons">
    <button type="button" class="nv-play" data-nv="play">▶ پلی</button>
    <button type="button" class="nv-classic" data-engine="classic">کلاسیک</button>
    <button type="button" class="nv-classic" data-nv="settings">تنظیمات</button>
  </div>
</div>`

// Liquid glass: a blurred copy of the letter is its height; the shader lights the slopes.
// Where the mouse is, the eased copy of it, and the sparks it leaves.
const mouse = { x: -999, y: -999, ex: 0, ey: 0 }
const sparks: { x: number, y: number, vx: number, vy: number, life: number }[] = []
function burst(x: number, y: number, count: number, speed: number): void {
  for (let i = 0; i < count && sparks.length < 240; i++) {
    const a = Math.random() * 7, v = Math.random() * speed
    sparks.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, life: 1 })
  }
}

let paintGlass: ((time: number) => void) | null = null
function makeGlass(canvas: HTMLCanvasElement): ((time: number) => void) | null {
  const gl = canvas.getContext('webgl', { premultipliedAlpha: true, preserveDrawingBuffer: true })
  if (!gl) return null
  const W = canvas.width, H = canvas.height
  const art = document.createElement('canvas'); art.width = W; art.height = H
  const g = art.getContext('2d')!
  const letters = new Path2D('M60 250L140 60L220 250M95 185H185 M290 55V250H390 M465 55V175C465 285 605 285 605 175V55 M675 250V55L795 250V55 M845 250L920 60L995 250M880 185H960')
  const layer = (blur: number) => {
    g.setTransform(1, 0, 0, 1, 0, 0); g.filter = 'none'; g.fillStyle = '#000'; g.fillRect(0, 0, W, H)
    g.filter = `blur(${blur}px)`; g.translate(0, 15)
    g.strokeStyle = '#fff'; g.lineWidth = 58; g.lineCap = g.lineJoin = 'round'; g.stroke(letters)
    return g.getImageData(0, 0, W, H).data
  }
  const sharp = layer(1), soft = layer(6), wide = layer(18)
  const data = new Uint8Array(W * H * 4)
  for (let i = 0; i < data.length; i += 4) data.set([soft[i], wide[i], sharp[i], 255], i)
  const program = gl.createProgram()!
  const add = (type: number, source: string) => {
    const shader = gl.createShader(type)!
    gl.shaderSource(shader, source); gl.compileShader(shader); gl.attachShader(program, shader)
  }
  add(gl.VERTEX_SHADER, 'attribute vec2 p;varying vec2 v;void main(){v=vec2(p.x+1.,1.-p.y)*.5;gl_Position=vec4(p,0,1);}')
  add(gl.FRAGMENT_SHADER, `precision highp float;varying vec2 v;uniform sampler2D s;uniform float t;uniform vec2 m;
float h(vec2 p){vec4 c=texture2D(s,p);return c.r*.55+c.g*.75;}
void main(){
  vec2 away=(v-m)*vec2(3.1,1.);float near=exp(-dot(away,away)*9.);
  vec2 u=v+normalize(away+.0001)*sin(length(away)*34.-t*7.)*near*.012+vec2(0.,sin(v.x*9.+t*2.2)*.006);
  vec4 c=texture2D(s,u);vec2 d=vec2(3./1056.,3./340.);
  vec3 n=normalize(vec3((h(u-vec2(d.x,0))-h(u+vec2(d.x,0)))*7.,(h(u-vec2(0,d.y))-h(u+vec2(0,d.y)))*7.,1.));
  float edge=1.-n.z;
  float flow=sin(v.x*7.+n.x*5.+t*.7)+sin(v.y*11.+n.y*6.-t*.5+sin(v.x*5.+t*.4)*2.);
  vec3 col=mix(vec3(.14,.02,.3),vec3(.45,.1,.8),.5+.25*flow);
  col+=vec3(.85,.62,1.)*pow(max(0.,sin(flow*2.2+n.y*4.)),7.)*.75;
  col+=vec3(1.,.97,.93)*pow(max(dot(n,normalize(vec3(-.45,-.65,.6))),0.),14.);
  col+=vec3(1.,.35,.95)*pow(max(dot(n,normalize(vec3(.5,.75,.4))),0.),7.)*.8;
  col+=vec3(.82,.6,1.)*pow(edge,1.6);
  float rim=smoothstep(.05,.45,c.b)*(1.-smoothstep(.55,.98,c.b));
  col+=vec3(.95,.88,1.)*rim*.9;
  col+=vec3(1.,.8,1.)*near*.35+vec3(1.)*pow(max(0.,sin((v.x+v.y*.4)*4.-t*1.6)),40.)*.6;
  float a=max(smoothstep(.2,.7,c.b)*.96,c.g*.22);
  gl_FragColor=vec4(min(col,1.)*a,a);
}`)
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null
  gl.useProgram(program)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture())
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, W, H, 0, gl.RGBA, gl.UNSIGNED_BYTE, data)
  for (const key of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, key, gl.CLAMP_TO_EDGE)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR)
  const clock = gl.getUniformLocation(program, 't'), at = gl.getUniformLocation(program, 'm')
  return time => {
    const box = canvas.getBoundingClientRect()
    gl.uniform2f(at, (mouse.x - box.left) / box.width, (mouse.y - box.top) / box.height)
    gl.uniform1f(clock, time / 1000); gl.drawArrays(gl.TRIANGLES, 0, 3) }
}

let root: HTMLElement | null = null
let frame = 0
let running = false
let shown = false
const stars = Array.from({ length: 170 }, () => ({ x: Math.random(), y: Math.random(), z: Math.random() }))

function draw(time: number): void {
  const canvas = root!.querySelector<HTMLCanvasElement>('.nv-sky')!
  const w = canvas.clientWidth, h = canvas.clientHeight
  if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h }
  const g = canvas.getContext('2d')!
  g.clearRect(0, 0, w, h)
  g.fillStyle = '#f1e4ff'
  for (const s of stars) {
    s.x = (s.x + 0.00012 + s.z * 0.0004) % 1
    g.globalAlpha = 0.35 + 0.65 * Math.abs(Math.sin(time / 700 + s.z * 30))
    // Near stars move more with the mouse, and step aside from it.
    let x = s.x * w - mouse.ex * s.z * 60, y = s.y * h - mouse.ey * s.z * 45
    const dx = x - mouse.x, dy = y - mouse.y, far = Math.hypot(dx, dy)
    if (far < 130 && far > 1) { x += dx / far * (130 - far) * 0.4; y += dy / far * (130 - far) * 0.4 }
    g.beginPath(); g.arc(x, y, 0.4 + s.z * 1.7, 0, 7); g.fill()
    if (far < 170) {
      g.strokeStyle = '#c98bff'; g.globalAlpha = (1 - far / 170) * 0.55; g.lineWidth = 1
      g.beginPath(); g.moveTo(x, y); g.lineTo(mouse.x, mouse.y); g.stroke()
    }
  }
  // A shooting star every few seconds.
  const t = (time % 3500) / 700
  if (t < 1) {
    const n = Math.floor(time / 3500)
    const x = w * ((n * 0.37) % 1) + t * 420, y = h * ((n * 0.21) % 0.5) + t * 190
    const tail = g.createLinearGradient(x - 140, y - 63, x, y)
    tail.addColorStop(0, 'transparent'); tail.addColorStop(1, '#fff')
    g.globalAlpha = 1 - t; g.strokeStyle = tail; g.lineWidth = 2
    g.beginPath(); g.moveTo(x - 140, y - 63); g.lineTo(x, y); g.stroke()
  }
  g.globalAlpha = 1
  for (let i = sparks.length - 1; i >= 0; i--) {
    const p = sparks[i]!
    p.x += p.vx; p.y += p.vy; p.vy += 0.03; p.life -= 0.018
    if (p.life <= 0) { sparks.splice(i, 1); continue }
    g.globalAlpha = p.life; g.fillStyle = p.life > 0.6 ? '#fff' : '#d28bff'
    g.beginPath(); g.arc(p.x, p.y, 0.5 + p.life * 2.2, 0, 7); g.fill()
  }
  g.globalAlpha = 1
  mouse.ex += ((mouse.x < -900 ? 0 : mouse.x / w - 0.5) - mouse.ex) * 0.07
  mouse.ey += ((mouse.y < -900 ? 0 : mouse.y / h - 0.5) - mouse.ey) * 0.07
  const move = (name: string, x: number, y: number, turn = 0) => {
    const part = root!.querySelector<HTMLElement>(name)!
    part.style.transform = `perspective(900px) translate(${mouse.ex * x}px, ${mouse.ey * y}px) rotateY(${mouse.ex * turn}deg) rotateX(${-mouse.ey * turn}deg)`
  }
  move('.nv-glass', 30, 20, 28)
  move('.nv-ring', -55, -35, 10)
  move('.nv-buttons', 14, 10)
  move('.nv-aurora', 90, 70)
  paintGlass?.(time)
  frame = requestAnimationFrame(draw)
}

/** Runs the animations only when the screen is visible and no game is running. */
function sync(): void {
  if (!root) return
  const live = shown && !running && !document.hidden
  root.classList.toggle('nv-still', !live)
  cancelAnimationFrame(frame)
  if (live) frame = requestAnimationFrame(draw)
  const play = root.querySelector<HTMLButtonElement>('[data-nv="play"]')!
  play.disabled = running
  words()
}

// A soft breath of air and a warm chime in a room: no buzzing oscillators.
function entrySound(): void {
  const audio = new AudioContext()
  const now = audio.currentTime, rate = audio.sampleRate
  const noise = (seconds: number, shape: (x: number) => number) => {
    const buffer = audio.createBuffer(2, rate * seconds, rate)
    for (let c = 0; c < 2; c++) buffer.getChannelData(c).forEach((_, i, all) => { all[i] = (Math.random() * 2 - 1) * shape(i / all.length) })
    return buffer
  }
  const out = audio.createGain(); out.gain.value = 0.5; out.connect(audio.destination)
  const room = audio.createConvolver(); room.buffer = noise(2.4, x => Math.pow(1 - x, 3.5))
  const wet = audio.createGain(); wet.gain.value = 0.35; room.connect(wet).connect(out)
  const air = audio.createBufferSource(); air.buffer = noise(1.6, x => Math.pow(Math.sin(Math.PI * x), 2))
  const filter = audio.createBiquadFilter(); filter.type = 'lowpass'
  filter.frequency.setValueAtTime(200, now); filter.frequency.exponentialRampToValueAtTime(2400, now + 0.8); filter.frequency.exponentialRampToValueAtTime(300, now + 1.6)
  const level = audio.createGain(); level.gain.value = 0.22
  air.connect(filter).connect(level); level.connect(out); level.connect(room); air.start(now)
  // Each note: the tone and two quieter overtones that die away sooner.
  ;[196, 392, 493.88, 587.33, 880].forEach((note, i) => [[1, 1], [2.0, 0.25], [3.01, 0.08]].forEach(([times, loud]) => {
    const o = audio.createOscillator(), v = audio.createGain(), start = now + 0.55 + i * 0.11
    o.frequency.value = note * times
    v.gain.setValueAtTime(0, start)
    v.gain.linearRampToValueAtTime(0.11 * loud, start + 0.03)
    v.gain.setTargetAtTime(0, start + 0.03, 0.55 / times)
    o.connect(v); v.connect(out); v.connect(room)
    o.start(start); o.stop(start + 3)
  }))
  // The tune of coming in: six quick glassy notes going up.
  ;[659.25, 783.99, 987.77, 1174.66, 1318.51, 1567.98].forEach((note, i) => {
    const o = audio.createOscillator(), v = audio.createGain(), start = now + 1.15 + i * 0.13
    o.frequency.value = note
    v.gain.setValueAtTime(0, start); v.gain.linearRampToValueAtTime(0.09, start + 0.015); v.gain.setTargetAtTime(0, start + 0.02, 0.18)
    o.connect(v); v.connect(out); v.connect(room)
    o.start(start); o.stop(start + 1.2)
  })
  setTimeout(() => void audio.close(), 5000)
}

/** Persian when the launcher is in Persian, else English. */
function words(): void {
  if (!root) return
  const fa = document.documentElement.lang === 'fa'
  root.dir = fa ? 'rtl' : 'ltr'
  root.querySelector('.nv-classic')!.textContent = fa ? 'کلاسیک' : 'CLASSIC'
  const play = root.querySelector('[data-nv="play"]')!
  root.querySelector('[data-nv="settings"]')!.textContent = fa ? '⚙ تنظیمات' : '⚙ SETTINGS'
  play.textContent = running ? (fa ? 'بازی در حال اجراست' : 'GAME IS RUNNING') : (fa ? '▶ پلی' : '▶ PLAY')
}

function mount(): void {
  if (root) return
  root = document.createElement('div')
  root.id = 'aluna-nova'
  root.innerHTML = markup
  document.body.append(root)
  paintGlass = makeGlass(root.querySelector<HTMLCanvasElement>('.nv-glass')!)
  root.addEventListener('pointermove', e => {
    if (running || (e.target as Element).closest('.ns')) return
    mouse.x = e.clientX; mouse.y = e.clientY
    burst(e.clientX, e.clientY, 2, 1.4)
  })
  root.addEventListener('pointerleave', () => { mouse.x = mouse.y = -999 })
  root.addEventListener('pointerdown', e => { if (!running && !(e.target as Element).closest('.ns')) burst(e.clientX, e.clientY, 60, 7) })
  new MutationObserver(words).observe(document.documentElement, { attributeFilter: ['lang'] })
  words()
  root.addEventListener('click', e => {
    const action = (e.target as Element).closest<HTMLElement>('[data-nv]')?.dataset.nv
    if (action === 'settings') openNativeSettings(root!)
    if (action === 'min') void getCurrentWindow().minimize()
    if (action === 'close') void getCurrentWindow().close()
  })
  document.addEventListener('visibilitychange', sync)
}

export function showNova(on: boolean, sound: boolean): void {
  mount()
  shown = on
  sync()
  if (on && sound) entrySound()
}

export function novaRunning(value: boolean): void {
  running = value
  sync()
}
