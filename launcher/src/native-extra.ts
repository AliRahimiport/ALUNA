// The options of Tequila's launcher that this engine reads. Each goes to the engine as a variable at Play.
type Extra = [env: string, label: string, choices: string]
const groups: [string, string, Extra[]][] = [
  ['Frames & sync', 'فریم و همگام‌سازی', [['FRAME_CAP', 'Output frame cap', 'off auto 30 60 90 120 144 165 180 240'], ['VSYNC', 'V-Sync', '1'], ['NO_TEARING', 'Block tearing', '1'], ['FG_CAMERA', 'Frame generation camera', 'real projection'], ['DLSS_PRESET', 'DLSS model preset', 'M L K J V'], ['FSR_FG_MOTION', 'FSR frame generation motion fix', '1']]],
  ['Performance', 'کارایی', [['ASYNC_COMPUTE', 'Async compute', '0 1'], ['SUBRENDER_WORKERS', 'Recording workers (0 = auto)', '0 5 6 7 8'], ['FAST_STARTUP', 'Fast startup', '0 1'], ['KEPT_MIPS_MB', 'Kept textures (MB)', '512 1024 2048 4096']]],
  ['Picture fixes', 'اصلاح تصویر', [['FOG_FILTER', 'Fog filter', '0 1'], ['STEADY_INDIRECT_LIGHT', 'Steady indirect light', '0 1'], ['RT_FAR_OBJECTS', 'Ray trace far objects', '0 1'], ['WEATHER_FIX', 'Weather fix', '0 1'], ['SHADOW_FIX', 'Shadow fix', '1'], ['RR_FORCE', 'Force Ray Reconstruction', '1'], ['ULTRAWIDE', 'Ultrawide', '1']]],
  ['Controls', 'کنترل', [['MNK', 'Keyboard and mouse', '0'], ['DS_PS5_FEEL', 'PS5 feel', '1'], ['DS_SPEAKER', 'DualSense speaker', '1 police'], ['LANGUAGE', 'Game language', 'en-US fr-FR de-DE es-ES ru-RU pl-PL ja-JP'], ['DS_HAPTICS', 'DualSense haptics', '0'], ['DS_TRIGGERS', 'DualSense triggers', '0'], ['DS_SPEAKER_GAIN_DB', 'DualSense speaker gain (dB)', '-12 -6 0 6 12']]],
  ['Trophies & messages', 'تروفی و پیام‌ها', [['ACHIEVEMENTS', 'Trophies', '0 1'], ['ACHIEVEMENT_SIZE', 'Trophy size', 'small normal large'], ['ACHIEVEMENT_PLACE', 'Trophy place', 'top-left top top-right bottom-left bottom bottom-right'], ['HIDE_PIPELINE_BANNER', 'Hide pipeline banner', '1']]],
]

export const extras = groups.flatMap(([, , list]) => list.map(([env, label, choices]) => ({
  key: `@LARP_${env}`, label, about: `LARP_${env}`, env: `LARP_${env}`, choices: choices.split(' '),
})))
export const extraSections = groups.map(([en, fa, list]): [[string, string], string[]] => [[en, fa], list.map(([env]) => `@LARP_${env}`)])
