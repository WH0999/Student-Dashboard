import { useEffect, useState, type JSX } from 'react'
import type { Profile } from '../../../shared/api'
import '../assets/ProfileSelector.css'

type ProfileLoadState =
  | { status: 'loading' }
  | { status: 'success'; profiles: Profile[] }
  | { status: 'error'; message: string }

interface ProfileSelectorProps {
  selectedProfileId: number | null
  onSelect: (profileId: number | null) => void
}

export function ProfileSelector({
  selectedProfileId,
  onSelect
}: ProfileSelectorProps): JSX.Element {
  const [loadState, setLoadState] = useState<ProfileLoadState>({ status: 'loading' })
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    let active = true

    async function loadProfiles(): Promise<void> {
      try {
        const profiles = await window.api.getProfiles()
        if (active) setLoadState({ status: 'success', profiles })
      } catch (error) {
        if (active) {
          setLoadState({
            status: 'error',
            message:
              error instanceof Error ? error.message : 'Profile konnten nicht geladen werden.'
          })
        }
      }
    }

    void loadProfiles()
    return () => {
      active = false
    }
  }, [attempt])

  function reloadProfiles(): void {
    onSelect(null)
    setLoadState({ status: 'loading' })
    setAttempt((previous) => previous + 1)
  }

  return (
    <section className="profile-selector" aria-label="Profilauswahl">
      <div className="profile-selector__content" aria-busy={loadState.status === 'loading'}>
        {loadState.status === 'loading' && <p role="status">Profile werden geladen …</p>}

        {loadState.status === 'error' && <p role="alert">{loadState.message}</p>}

        {loadState.status === 'success' &&
          (loadState.profiles.length === 0 ? (
            <p role="status">
              Noch keine Profile vorhanden. Für den Stundenplan wird ein Profil benötigt.
            </p>
          ) : (
            <>
              <label htmlFor="dashboard-profile">Profil</label>
              <select
                id="dashboard-profile"
                value={selectedProfileId ?? ''}
                onChange={(event) =>
                  onSelect(event.target.value === '' ? null : Number(event.target.value))
                }
              >
                <option value="">Profil auswählen</option>
                {loadState.profiles.map((profile) => (
                  <option key={profile.id} value={profile.id}>
                    {profile.name} · {profile.dhbw} · {profile.course}
                  </option>
                ))}
              </select>
            </>
          ))}
      </div>

      <button
        className="profile-selector__reload"
        type="button"
        onClick={reloadProfiles}
        disabled={loadState.status === 'loading'}
      >
        Erneut laden
      </button>
    </section>
  )
}
