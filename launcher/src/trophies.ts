import { invoke } from '@tauri-apps/api/core'
import catalog from './trophy-names.json'
import { esc } from './ui'
import { state } from './state'

const names = catalog.names.en as string[][]

async function openTrophies() {
  const got = new Map(await invoke<[number, number][]>('list_trophies', { dataDir: state.config!.paths.dataDir }))
  const done = names.filter((_, i) => got.get(i + 1) === 100).length
  const dialog = document.createElement('dialog')
  dialog.className = 'trophy-room'
  dialog.innerHTML = `<header><img src="/trophies/55.png" alt=""><div><h2>TROPHIES</h2><p>${done} / ${names.length}</p><progress max="${names.length}" value="${done}"></progress></div><button type="button">✕</button></header>
    <ul>${names.map(([name, about], i) => {
      const percent = got.get(i + 1) ?? 0
      return `<li class="${percent === 100 ? 'on' : ''}"><img loading="lazy" src="/trophies/${i + 1}.png" alt=""><div><b>${esc(name)}</b><span>${esc(about)}</span></div><em>${percent === 100 ? '✓' : percent ? percent + '%' : catalog.worth[i]}</em></li>`
    }).join('')}</ul>`
  dialog.querySelector('button')!.onclick = () => dialog.close()
  dialog.onclose = () => dialog.remove()
  document.body.append(dialog)
  dialog.showModal()
}

document.addEventListener('click', event => {
  if ((event.target as Element).closest('#trophy-open')) void openTrophies()
})
