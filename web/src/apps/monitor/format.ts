import { formatSize } from '../files/paths.ts'

export const percent = (share: number) => `${Math.round(share * 100)}%`
export const celsius = (value: number | null) => (value === null ? null : `${value.toFixed(1)} °C`)
export const gigahertz = (mhz: number) => `${(mhz / 1000).toFixed(2)} GHz`
export const rate = (bytesPerSecond: number) => `${formatSize(Math.round(bytesPerSecond))}/s`
export const watts = (value: number) => `${Math.abs(value).toFixed(1)} W`

export function duration(seconds: number): string {
  const minutes = Math.floor(seconds / 60)
  const [days, hours, rest] = [Math.floor(minutes / 1440), Math.floor((minutes % 1440) / 60), minutes % 60]
  if (days) return `${days} d ${hours} h`
  return hours ? `${hours} h ${rest} min` : `${rest} min`
}

/** Memory is counted in powers of two, unlike storage. */
export const memory = (bytes: number) =>
  bytes >= 2 ** 30 ? `${(bytes / 2 ** 30).toFixed(1)} GB` : `${Math.round(bytes / 2 ** 20)} MB`

/** A tidy top for a chart: 1, 2, 5 or 10 times a power of ten. */
export function niceCeiling(value: number, least: number): number {
  const target = Math.max(value, least)
  const power = 10 ** Math.floor(Math.log10(target))
  return [1, 2, 5, 10].map((n) => n * power).find((n) => n >= target * 0.999)!
}
