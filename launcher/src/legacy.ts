import './legacy.css'
import { invoke } from '@tauri-apps/api/core'
import { applyWithUndo, graphicsPresets } from './graphics-presets'
import { el, tx } from './render'
import { state } from './state'
import type { Values } from './types'

type Mode = '' | 'nort' | 'pascal'

let installed: Record<string, boolean> | undefined

/** The engine this card needs, judged by its name. */
export function legacyFor(gpu: string): Mode {
  if (/GTX\s*(10[5-8]0|9[5-8]0)|TITAN X/i.test(gpu)) return 'pascal'
  if (/GTX\s*16[56]0|RX\s*5[3567]00(?!\d)/i.test(gpu)) return 'nort'
  return ''
}

// Low-detail values of SHADDER 12.0's two legacy presets.
const detail: Values = {
  bvh_quality: 'low', rt_local_shadows: 'low', rt_directional_shadows: 'low', directional_shadow_quality: 'medium',
  particle_quality: 'low', lod_scale: '0.75', rt_lod_light_shadows: 'off', rt_dynamic_shadows: 'off', grass_lod: '0.5',
  small_cull_threshold: '2', shadow_grass_shadows: 'low', shadow_particle_shadows: 'off', shadow_long_shadows: 'off',
  tree_tessellation_enabled: 'off', water_tessellation_quality: 'low', water_simulation_quality: 'low',
  volumetrics_quality: 'low', volumetrics_lighting_quality: 'low', volumetrics_raymarch_resolution_unclamped: 'off',
  deepsurface_quality: 'low', fur_display_quality: 'low', hair_gpu_memory_budget: 'low', hair_simulation_quality: 'low',
  ped_max_texture_quality: 'medium', pom_quality: 'low',
}

/** Skip anything this build does not offer. */
function offered(settings: Values): Values {
  return Object.fromEntries(Object.entries(settings).filter(([key, value]) => {
    const def = state.definitions.get(key)
    return def && (!def.choices.length || def.choices.includes(value) || value === 'default')
  }))
}

export function applyLegacy(mode: Mode): void {
  if (!mode) {
    if (!state.config.launch.compat) return
    const balanced = graphicsPresets().find(preset => preset.id === 'balanced')!
    const reset = Object.fromEntries(Object.keys(detail).map(key => [key, 'default']))
    applyWithUndo({
      launch: { ...balanced.launch, compat: '', resolution: 'default', streamBudget: null, cardBudget: null, keptMipsMb: null },
      settings: offered({ ...reset, ...balanced.settings, ray_reconstruction: 'default', frame_rate: 'default' }),
    }, 'Standard')
    return
  }
  const nort = mode === 'nort'
  const density = nort ? '50%' : '40%'
  applyWithUndo({
    launch: {
      compat: mode, console: 'series-s', alunaPlus: false, resolution: '1280x720', streamBudget: nort ? 1500 : 1400,
      cardBudget: nort ? 3600 : 3400, keptMipsMb: 64, lowVramRt: false, mipBias: null, dlssPreset: 'default',
      dlssInt8: 'off', useMfgUnlocker: false, weatherFix: true, vsync: false, allowTearing: false,
    },
    settings: offered({
      ...detail,
      upscaler: 'fsr', upscaler_mode: nort ? 'balanced' : 'performance', upscaler_sharpening: '0.3',
      upscaler_sharpener: 'rcas', ray_reconstruction: 'off', frame_generator: 'fsr',
      frame_generation: nort ? '2x' : 'off', frame_rate: '60', reflex: 'off', texture_detail: '2 levels down',
      draw_scale: '60%', crowd_density: density, traffic_density: density,
      motion_blur: 'off', depth_of_field: 'off', vignette: 'off', aim_vignette: 'off', dark_edges: 'off', heat_haze: 'off',
    }),
  }, mode === 'nort' ? 'RX 5000 / GTX 16' : 'GTX 10')
}

const cards: [Mode, string, string][] = [
  ['', 'Standard', 'RTX graphic card'],
  ['pascal', 'GTX 10 series', 'Mesh shader emulation engine'],
  ['nort', 'RX 5000 / GTX 16', 'Engine without ray tracing'],
]

export function renderLegacy(): string {
  const active = state.config.launch.compat ?? ''
  const recommended = legacyFor(state.hardware?.gpu ?? '')
  const pending = state.hardwarePending || !state.settingsLoaded || !!state.editingProfile
  const buttons = cards.map(([mode, title, about]) => {
    const status = !mode || !installed ? '' : installed[mode] ? tx('Engine installed') : tx('Engine files missing')
    const badge = mode && mode === recommended ? `<em>${tx('For your graphics card')}</em>` : ''
    return `<button type="button" class="legacy-card${mode && installed && !installed[mode] ? ' missing' : ''}" data-legacy="${mode}"
      aria-pressed="${mode === active}"${pending ? ' disabled' : ''}><b dir="auto">${tx(title)}</b><span>${tx(about)}</span>${status ? `<small>${status}</small>` : ''}${badge}</button>`
  }).join('')
  const warning = recommended && recommended !== active
    ? `<p class="legacy-note" role="status">${tx('Your graphics card needs a legacy engine. Choose the marked card.')}</p>` : ''
  const note = active
    ? `<p class="legacy-note">${tx('Experimental. No ray tracing; the first run builds shaders while you play.')}</p>` : ''
  return `<section id="legacy-presets" aria-labelledby="legacy-title"><h2 id="legacy-title">${tx('Legacy graphics cards')}</h2>
    ${warning}<div class="legacy-cards">${buttons}</div>${note}</section>`
}

/** Look for the engine files, then repaint the section if the answer changed. */
export function checkLegacy(): void {
  void invoke<Record<string, boolean>>('legacy_engines', { larpExe: state.config.paths.larpExe }).then(result => {
    if (JSON.stringify(result) === JSON.stringify(installed)) return
    installed = result
    const section = el('legacy-presets')
    if (section) section.outerHTML = renderLegacy()
  }).catch(() => undefined)
}

document.addEventListener('click', event => {
  const card = (event.target as Element).closest<HTMLElement>('[data-legacy]')
  if (card) applyLegacy(card.dataset.legacy as Mode)
})
