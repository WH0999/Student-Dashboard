import { useState } from "react";

export function DashboardPage() {

    const [count, setCounter] = useState(0);

    function handleClick() {
        setCounter(count + 1);
    }

    return (
        <>
            <h1>counter</h1>
            <p>{count}</p>

            <button onClick={handleClick}>Klick Mich</button>
        </>
    );
}