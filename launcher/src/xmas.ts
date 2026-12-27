import './xmas.css'

const layer = document.createElement('div')
layer.className = 'xmas'
layer.setAttribute('aria-hidden', 'true')
layer.innerHTML = '<i class="snow"></i><i class="snow far"></i><i class="lights"></i><i class="lights b"></i>'
document.body.append(layer)

// Stop all motion while another window (the game) has the focus.
const pause = (paused: boolean) => document.documentElement.classList.toggle('xmas-paused', paused)
window.addEventListener('blur', () => pause(true))
window.addEventListener('focus', () => pause(false))
