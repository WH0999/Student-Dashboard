import { useState, type JSX } from 'react'
import { LectureStatus } from '@renderer/components/LectureStatus'
import { ProfileSelector } from '@renderer/components/ProfileSelector'
import { DashboardHeader } from './DashboardHeader'
import { TimetableCard } from './TimetableCard'
import { TasksCard } from './TasksCard'
import { NotesCard } from './NotesCard'
import { CommuteCard } from './CommuteCard'

export function DashboardPage(): JSX.Element {
  const [selectedProfileId, setSelectedProfileId] = useState<number | null>(null)

  return (
    <main>
      <LectureStatus />
      <DashboardHeader />
      <ProfileSelector selectedProfileId={selectedProfileId} onSelect={setSelectedProfileId} />

      <div className="dashboard-page">
        <TimetableCard key={selectedProfileId ?? 'no-profile'} profileId={selectedProfileId} />
        <TasksCard />
        <NotesCard />
        <CommuteCard />
      </div>
    </main>
  )
}
