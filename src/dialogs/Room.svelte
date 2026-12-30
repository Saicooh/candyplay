<script lang="ts">
  import { changeRoom, aside } from '../commands/room.svelte'
  import { play } from '../commands/playback.svelte'
  import { t } from '../lib/i18n'
  import { dialogs } from '../state/dialogs.svelte'
  import { room } from '../state/room.svelte'

  type Name = 'roomAlone' | 'roomChange' | 'roomEnd' | 'roomHost' | 'roomKick'
  // The person can leave while the question is on screen.
  const name = dialogs.name as Name
  const { person } = dialogs
  const host = room.nameOf(room.view?.host)

  function confirm() {
    if (name === 'roomAlone') return void play(dialogs.media!, { ...aside.start, alone: true })
    if (name === 'roomChange') return void changeRoom()
    dialogs.close()
    if (name === 'roomEnd') void room.send({ type: 'end' })
    else if (person) void room.send({ type: name === 'roomHost' ? 'host' : 'kick', id: person.id })
  }
</script>

<p>
  {name === 'roomAlone' && room.view?.status !== 'in'
    ? t('dialogs.roomAlone.lost')
    : t(`dialogs.${name}.text`, { host, name: person?.name ?? '' })}
</p>
<div class="actions end">
  <button class="btn plain" onclick={dialogs.close}>{t('common.cancel')}</button>
  <button class="btn primary" onclick={confirm}>{t(`dialogs.${name}.confirm`)}</button>
</div>
