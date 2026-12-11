import { createContext } from "react"

/** One timing for the whole dashboard: short and calm, as app UI should be. */
export const MOTION = { duration: 0.22, stagger: 0.035, maxStagger: 10 } as const

/** Position of an item among its siblings, so grids can stagger their reveal. */
export const RevealOrder = createContext(0)
