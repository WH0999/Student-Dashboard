import { useState, type JSX } from 'react'

export function DashboardPage(): JSX.Element {
  const [count, setCounter] = useState(0)

  function handleClick(): void {
    setCounter(count + 1)
  }

  return (
    <>
      <h1>counter</h1>
      <p>{count}</p>

      <button onClick={handleClick}>Klick Mich</button>
    </>
  )
}
