import { LectureStatus } from '@renderer/components/LectureStatus'
import { DashboardHeader } from './DashboardHeader'
import { TimetableCard } from './TimetableCard'
import { TasksCard } from './TasksCard'
import { NotesCard } from './NotesCard'
import { CommuteCard } from './CommuteCard'

export function DashboardPage() {

  return (
    <main>
      <LectureStatus />
      <DashboardHeader />

      <div className='dashboard-page'>
        <TimetableCard />
        <TasksCard />
        <NotesCard />
        <CommuteCard />
      </div>
    </main>
  )
}
