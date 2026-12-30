// Every option of the Native engine. A chosen value goes to the engine at Play; "default" leaves it alone.
import './native-settings.css'
import base from './native-settings.json'
import { extras, extraSections } from './native-extra'

const all: { key: string; label: string; about: string; env: string | null; choices: string[] }[] = [...base, ...extras]

const KEY = 'aluna-native-settings'
const load = (): Record<string, string> => {
  try { return JSON.parse(localStorage.getItem(KEY) ?? '{}') } catch { return {} }
}

export function nativeOverrides(): [string, string, string | null][] {
  const chosen = load()
  const launch = Object.keys(chosen).filter(k => k.startsWith('@')).map((k): [string, string, string | null] => [k, chosen[k]!, k.startsWith('@LARP_') ? k.slice(1) : null])
  return [...base.filter(s => chosen[s.key]).map((s): [string, string, string | null] => [s.key, chosen[s.key]!, s.env]), ...launch]
}

// A preset replaces the quality choices; display, HDR, HUD and controls stay.
const QUALITY = ['upscaler_mode', 'texture_detail', 'sharper_textures', 'mip_bias', 'draw_scale', 'crowd_density', 'traffic_density', 'full_reflections', 'ray_tracing', 'path_tracing', 'ray_reconstruction', 'neural_rendering']
const presets: [string, string, string, Record<string, string>][] = [
  ['Series S', 'سری S', 'series-s', {}],
  ['Series X', 'سری X', 'series-x', { sharper_textures: 'on' }],
  ['Performance', 'کارایی', 'series-s', { upscaler_mode: 'performance', draw_scale: '80%', texture_detail: '1 level down' }],
  ['Max quality', 'بالاترین کیفیت', 'series-x', { sharper_textures: 'on', draw_scale: '125%', full_reflections: 'on', ray_tracing: 'hardware', ray_reconstruction: 'on' }],
]

function presetBar(host: HTMLElement, fa: boolean): HTMLElement {
  const bar = document.createElement('div')
  bar.className = 'ns-presets'
  const chosen = load()
  const save = (now: Record<string, string>) => localStorage.setItem(KEY, JSON.stringify(now))
  presets.forEach(([en, persian, console, values]) => {
    const button = document.createElement('button')
    button.type = 'button'
    button.textContent = fa ? persian : en
    const active = chosen['@console'] === console && QUALITY.every(k => (chosen[k] ?? '') === (values[k] ?? ''))
    button.setAttribute('aria-pressed', String(active))
    button.addEventListener('click', () => {
      const now = load()
      for (const k of QUALITY) delete now[k]
      save({ ...now, ...values, '@console': console })
      openNativeSettings(host)
    })
    bar.append(button)
  })
  const options: [string, string, string, [string, string][]][] = [
    ['@stream_budget', 'Streaming memory', 'حافظهٔ استریم', ['4096', '6144', '8192', '12288'].map(v => [v, `${v} MB`])],
    ['@card_budget', 'Video memory budget', 'بودجهٔ حافظهٔ کارت', ['6144', '8192', '10240', '12288', '16384'].map(v => [v, `${v} MB`])],
    ['@skip_intro', 'Intro videos', 'ویدیوهای شروع', [['off', fa ? 'پخش شود' : 'Play']]],
  ]
  for (const [key, en, persian, choices] of options) {
    const label = document.createElement('label')
    label.textContent = fa ? persian : en
    const select = document.createElement('select')
    select.add(new Option(key === '@skip_intro' ? (fa ? 'رد شود' : 'Skip') : (fa ? 'خودکار' : 'Auto'), ''))
    for (const [value, text] of choices) select.add(new Option(text, value))
    select.value = chosen[key] ?? ''
    select.addEventListener('change', () => {
      const now = load()
      if (select.value) now[key] = select.value
      else delete now[key]
      save(now)
    })
    label.append(select)
    bar.append(label)
  }
  return bar
}

// Tabs and sections, by topic. A key that is not listed lands in Advanced.
type Title = [en: string, fa: string]
type Tab = { id: string; title: Title; sections: [Title, string[]][] }
const tabs: Tab[] = [
  { id: 'display', title: ['Display', 'نمایش'], sections: [
    [['Window & resolution', 'پنجره و رزولوشن'], ['resolution', 'display_mode', 'scaling_mode']],
    [['Frame rate', 'نرخ فریم'], ['frame_rate', 'sync_interval']],
  ] },
  { id: 'upscaling', title: ['Upscaling', 'آپ‌اسکیل'], sections: [
    [['Upscaler', 'آپ‌اسکیلر'], ['upscaler', 'upscaler_mode', 'upscaler_sharpening', 'upscaler_sharpener', 'dlss_preset', 'fsr4_int8', 'taa']],
    [['Frame generation & latency', 'تولید فریم و تأخیر'], ['frame_generation', 'frame_generator', 'reflex', 'frame_warp', 'frame_warp_reach']],
    [['Neural rendering (DLSS 5)', 'رندر عصبی (DLSS 5)'], ['neural_rendering', 'neural_rendering_scale', 'nr_passes', 'nr_intensity', 'nr_structure', 'nr_tone', 'nr_color_tone', 'nr_skin']],
  ] },
  { id: 'raytracing', title: ['Ray Tracing', 'ری‌تریسینگ'], sections: [
    [['Ray tracing', 'ری‌تریسینگ'], ['ray_tracing', 'path_tracing', 'beer_rr', 'standalone_rtao', 'distant_rt_shadows']],
    [['Ray Reconstruction', 'بازسازی پرتو'], ['ray_reconstruction', 'rr_preset']],
    [['Hardware acceleration', 'شتاب سخت‌افزاری'], ['hw_rt_host', 'hw_rt_positions', 'hw_rt_compact']],
  ] },
  { id: 'hdrfx', title: ['HDR & FX', 'HDR و افکت‌ها'], sections: [
    [['HDR', 'HDR'], ['hdr', 'hdr_peak_brightness', 'hdr_black_level', 'hdr_brightness', 'hdr_paper_white']],
    [['Color & light', 'رنگ و نور'], ['gamma', 'exposure', 'color_temperature', 'yellow_filter', 'shadow_lift', 'fog_cap']],
    [['Screen effects', 'افکت‌های صفحه'], ['motion_blur', 'motion_blur_limit', 'motion_blur_scale', 'depth_of_field', 'lens_flare', 'heat_haze', 'screen_overlay']],
    [['Screen darkening', 'تاریکی لبه‌ها'], ['vignette', 'aim_vignette', 'dark_edges', 'darkening_strength']],
  ] },
  { id: 'world', title: ['World', 'دنیای بازی'], sections: [
    [['Textures', 'بافت‌ها'], ['texture_detail', 'sharper_textures', 'mip_bias']],
    [['Density & distance', 'تراکم و فاصلهٔ دید'], ['draw_scale', 'crowd_density', 'traffic_density']],
    [['Lighting & weather', 'نورپردازی و آب‌وهوا'], ['weather', 'water_light', 'full_reflections', 'reflection_estimate', 'mirror_light', 'light_estimate', 'neutral_probe']],
  ] },
  { id: 'interface', title: ['Interface', 'رابط کاربری'], sections: [
    [['HUD', 'HUD'], ['hud_placement', 'hud_scale']],
    [['Performance overlay', 'نمایشگر عملکرد'], ['overlay_mode', 'panel_side', 'panel_scale', 'panel_opacity', 'perf_alerts']],
  ] },
  { id: 'controls', title: ['Controls & camera', 'کنترل و دوربین'], sections: [
    [['First person', 'اول شخص'], ['first_person', 'first_person_fov', 'first_person_key']],
    [['Shortcuts', 'کلیدهای میانبر'], ['overlay_key']],
  ] },
  { id: 'engine', title: ['Engine', 'موتور'], sections: extraSections },
  { id: 'advanced', title: ['Advanced', 'پیشرفته'], sections: [
    [['Memory & fixes', 'حافظه و رفع اشکال'], ['nvapi_cvv', 'leave_out', 'rain_fix']],
  ] },
]
const listed = new Set(tabs.flatMap(t => t.sections.flatMap(([, keys]) => keys)))
const rest = all.filter(s => !listed.has(s.key)).map(s => s.key)
if (rest.length) tabs[tabs.length - 1]!.sections.push([['Other', 'سایر'], rest])
let openTab = 'display'

export function openNativeSettings(host: HTMLElement): void {
  host.querySelector('.ns')?.remove()
  const fa = document.documentElement.lang === 'fa'
  const chosen = load()
  const box = document.createElement('div')
  box.className = 'ns'
  // The options' names and texts are English: left to right, though the screen around them is Persian.
  box.dir = 'ltr'
  box.innerHTML = `<div class="ns-brand" aria-label="ALUNA">${[...'ALUNA'].map((c, i) => `<b style="--i:${i}" aria-hidden="true">${c}</b>`).join('')}<i></i><i></i><i></i><i></i></div>
    <header><h2>${fa ? 'تنظیمات موتور نیتیو' : 'Native engine settings'}</h2>
    <input type="search" placeholder="${fa ? 'جستجو' : 'Search'}">
    <button type="button" data-ns="reset-tab">${fa ? 'پیش‌فرض این بخش' : 'Reset tab'}</button>
    <button type="button" data-ns="reset">${fa ? 'همه پیش‌فرض' : 'Reset all'}</button>
    <button type="button" data-ns="close">${fa ? 'ذخیره و بستن' : 'Done'}</button></header><nav class="ns-tabs" role="tablist" dir="${fa ? 'rtl' : 'ltr'}"></nav><div class="ns-list"></div>`
  const list = box.querySelector('.ns-list')!
  const nav = box.querySelector('.ns-tabs')!
  const search = box.querySelector<HTMLInputElement>('input[type=search]')!
  const tl = (title: Title) => title[fa ? 1 : 0]
  const makeRow = (s: (typeof all)[number]) => {
    const row = document.createElement('label')
    const text = document.createElement('span')
    const name = document.createElement('b'), about = document.createElement('small')
    name.textContent = s.label; about.textContent = s.about
    text.append(name, about)
    let field: HTMLSelectElement | HTMLInputElement
    if (s.choices.length) {
      field = document.createElement('select')
      field.add(new Option(fa ? 'پیش‌فرض' : 'Default', ''))
      for (const c of s.choices) field.add(new Option(s.key.startsWith('@') && c === '1' ? (fa ? 'روشن' : 'On') : s.key.startsWith('@') && c === '0' && !s.key.endsWith('WORKERS') && !s.key.endsWith('_DB') ? (fa ? 'خاموش' : 'Off') : c, c))
    } else {
      field = document.createElement('input')
      field.placeholder = fa ? 'پیش‌فرض' : 'Default'
    }
    field.value = chosen[s.key] ?? ''
    field.dir = 'ltr'
    row.classList.toggle('is-set', !!field.value)
    field.addEventListener('change', () => {
      const now = load()
      const value = field.value.trim()
      if (value) now[s.key] = value
      else delete now[s.key]
      localStorage.setItem(KEY, JSON.stringify(now))
      row.classList.toggle('is-set', !!value)
    })
    row.append(text, field)
    return row
  }
  for (const tab of tabs) {
    const button = document.createElement('button')
    button.type = 'button'
    button.role = 'tab'
    button.dataset.nsTab = tab.id
    button.textContent = tl(tab.title)
    nav.append(button)
    for (const [title, keys] of tab.sections) {
      const section = document.createElement('section')
      section.dataset.tab = tab.id
      const head = document.createElement('h3')
      head.dir = fa ? 'rtl' : 'ltr'
      head.textContent = tl(title)
      section.append(head)
      for (const key of keys) {
        const s = all.find(o => o.key === key)
        if (s) section.append(makeRow(s))
      }
      list.append(section)
    }
  }
  // A search looks through every tab; an empty box shows only the open tab.
  const show = () => {
    const q = search.value.trim().toLowerCase()
    list.querySelectorAll<HTMLElement>('section').forEach(section => {
      let found = false
      section.querySelectorAll<HTMLElement>('label').forEach(row => {
        row.hidden = !!q && !row.textContent!.toLowerCase().includes(q)
        found ||= !row.hidden
      })
      section.hidden = q ? !found : section.dataset.tab !== openTab
    })
    nav.querySelectorAll<HTMLElement>('button').forEach(b => b.setAttribute('aria-selected', String(!q && b.dataset.nsTab === openTab)))
    box.querySelector<HTMLButtonElement>('[data-ns=reset-tab]')!.disabled = !!q
  }
  search.addEventListener('input', show)
  nav.addEventListener('click', e => {
    const id = (e.target as HTMLElement).dataset.nsTab
    if (!id) return
    openTab = id
    search.value = ''
    show()
    list.scrollTop = 0
  })
  box.querySelector('header')!.after(presetBar(host, fa))
  show()
  box.addEventListener('click', e => {
    const action = (e.target as HTMLElement).dataset.ns
    if (action === 'reset') { localStorage.removeItem(KEY); openNativeSettings(host) }
    if (action === 'reset-tab') {
      const now = load()
      for (const [, keys] of tabs.find(t => t.id === openTab)!.sections) for (const key of keys) delete now[key]
      localStorage.setItem(KEY, JSON.stringify(now))
      openNativeSettings(host)
    }
    if (action === 'close') box.remove()
  })
  host.append(box)
}
