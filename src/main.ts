import './language'
import '@fontsource/fredoka/latin-600.css'
import './styles/index.css'
import { invoke } from '@tauri-apps/api/core'
import { mount } from 'svelte'
import App from './App.svelte'
import type { Trouble } from './lib/types'
import Recovery from './Recovery.svelte'
import { watchErrors } from './state/errors'
import { native } from './state/native'

watchErrors()
const target = document.getElementById('app')!
const trouble = native ? await invoke<Trouble | null>('trouble').catch(() => null) : null
if (trouble) mount(Recovery, { target, props: { trouble } })
else mount(App, { target })
