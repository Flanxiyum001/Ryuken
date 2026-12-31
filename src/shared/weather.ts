import type { City, WeatherNow } from './types'

/** Open-Meteo: free, no key, no account. Only the chosen city's coordinates are sent. */
export async function fetchWeather(c: City, fahrenheit: boolean): Promise<WeatherNow> {
  const q = new URLSearchParams({
    latitude: String(c.lat), longitude: String(c.lon), timezone: 'auto', forecast_days: '2',
    current: 'temperature_2m,weather_code,wind_speed_10m,is_day', hourly: 'temperature_2m',
    daily: 'temperature_2m_max,temperature_2m_min', temperature_unit: fahrenheit ? 'fahrenheit' : 'celsius',
  })
  const r = await fetch(`https://api.open-meteo.com/v1/forecast?${q}`)
  if (!r.ok) throw new Error(`Weather service answered ${r.status}`)
  return readForecast(await r.json())
}

export function readForecast(d: any): WeatherNow {
  // Times come back in the city's own zone, so compare them as text.
  const from = Math.max(0, d.hourly.time.findIndex((t: string) => t.slice(0, 13) >= d.current.time.slice(0, 13)))
  return {
    temp: d.current.temperature_2m, code: d.current.weather_code, wind: d.current.wind_speed_10m, isDay: !!d.current.is_day,
    high: d.daily.temperature_2m_max[0], low: d.daily.temperature_2m_min[0],
    hours: Array.from({ length: 6 }, (_, i) => from + i * 2).filter((i) => i < d.hourly.time.length)
      .map((i) => ({ hour: Number(d.hourly.time[i].slice(11, 13)), temp: d.hourly.temperature_2m[i] })),
  }
}

export async function searchCity(name: string): Promise<City[]> {
  const r = await fetch(`https://geocoding-api.open-meteo.com/v1/search?${new URLSearchParams({ name, count: '5' })}`)
  if (!r.ok) throw new Error(`City search answered ${r.status}`)
  const d = (await r.json()) as { results?: any[] }
  return (d.results ?? []).map((x) => ({ name: [x.name, x.admin1, x.country_code].filter(Boolean).join(', '), lat: x.latitude, lon: x.longitude }))
}

export function describe(code: number): { icon: 'sun' | 'partly' | 'cloud' | 'fog' | 'rain' | 'snow' | 'storm'; text: string } {
  if (code === 0) return { icon: 'sun', text: 'Clear' }
  if (code <= 2) return { icon: 'partly', text: 'Some cloud' }
  if (code === 3) return { icon: 'cloud', text: 'Overcast' }
  if (code <= 48) return { icon: 'fog', text: 'Fog' }
  if (code <= 57) return { icon: 'rain', text: 'Drizzle' }
  if (code <= 67) return { icon: 'rain', text: 'Rain' }
  if (code <= 77) return { icon: 'snow', text: 'Snow' }
  if (code <= 82) return { icon: 'rain', text: 'Showers' }
  if (code <= 86) return { icon: 'snow', text: 'Snow showers' }
  return { icon: 'storm', text: 'Thunderstorm' }
}
