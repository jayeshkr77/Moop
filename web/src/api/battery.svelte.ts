/** The phone's battery, for the menu bar. Updated by events from the phone. */
class BatteryLevel {
  level = $state.raw<{ percent: number; charging: boolean } | null>(null)
}

export const battery = new BatteryLevel()
