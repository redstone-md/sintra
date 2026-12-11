import { useContext, type ReactNode } from "react"
import { MotionConfig } from "motion/react"

import { BlurFade } from "@/components/ui/blur-fade"
import { MOTION, RevealOrder } from "@/shared/lib/motion"

/**
 * Every animation in the app runs inside this: with the system's reduce-motion
 * setting on, motion drops transforms and keeps only fades.
 */
export function MotionProvider({ children }: { children: ReactNode }) {
  return (
    <MotionConfig reducedMotion="user" transition={{ duration: MOTION.duration, ease: "easeOut" }}>
      {children}
    </MotionConfig>
  )
}

type RevealProps = { children: ReactNode; className?: string; index?: number; layout?: boolean }

/** Fades an item in on mount, a little after the one before it. */
export function Reveal({ children, className, index, layout = false }: RevealProps) {
  const inherited = useContext(RevealOrder)
  const order = Math.min(index ?? inherited, MOTION.maxStagger)
  return (
    <BlurFade
      className={className}
      direction="up"
      offset={8}
      blur="3px"
      duration={MOTION.duration}
      delay={order * MOTION.stagger}
      // Position only: a card that grows pushes its neighbours smoothly instead of making them jump.
      layout={layout ? "position" : undefined}
    >
      {children}
    </BlurFade>
  )
}
