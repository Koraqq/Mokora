import { act, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { Toaster, showToast } from './sonner'

describe('showToast', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('a toast that takes the place of a sticky one closes by itself', () => {
    render(<Toaster />)
    act(() => {
      showToast('info', 'waiting', { id: 'game', duration: Infinity })
      vi.advanceTimersByTime(60_000)
    })
    expect(screen.getByText('waiting')).toBeTruthy()

    act(() => {
      showToast('success', 'starting', { id: 'game' })
      vi.advanceTimersByTime(100)
    })
    expect(screen.getByText('starting')).toBeTruthy()
    act(() => {
      vi.advanceTimersByTime(10_000)
    })
    act(() => {
      vi.advanceTimersByTime(1_000)
    })
    expect(screen.queryByText('starting')).toBeNull()
  })
})
