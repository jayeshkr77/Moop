import { places, type Place } from './files.ts'

/** The phone's main folders. They appear once its owner allows access to storage. */
class PlaceList {
  all = $state.raw<Place[]>([])
  storageLocked = $derived(this.all.some((p) => p.kind === 'storage' && !p.readable))
  home = $derived(this.all.find((p) => p.kind === 'home'))

  async refresh() {
    this.all = await places()
  }
}

export const placeList = new PlaceList()
