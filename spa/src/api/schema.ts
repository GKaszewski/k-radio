import { z } from "zod"

export const ErrorResponse = z.object({
  error: z.object({ code: z.string(), message: z.string() }),
})

export const UserResponse = z.object({
  id: z.string(),
  username: z.string(),
  email: z.string(),
})

export const RefreshedResponse = z.object({
  accessToken: z.string(),
  refreshToken: z.string(),
})

export const SignedInResponse = RefreshedResponse

export const ServerResponse = z.object({ isRegistrationOpen: z.boolean() })

export const LibraryResponse = z.object({
  address: z.string(),
  username: z.string(),
  countsPlays: z.boolean(),
  publishesStations: z.boolean(),
  songCount: z.number(),
  refreshedAt: z.string().nullable(),
})

export const RuleOptionsResponse = z.object({
  artists: z.array(z.string()),
  genres: z.array(z.string()),
  playlists: z.array(z.object({ id: z.string(), name: z.string() })),
  hasCharts: z.boolean(),
})

export const Selector = z.object({
  kind: z.enum(["artist", "playlist", "genre"]),
  value: z.string(),
})

export const Rules = z.object({
  playFrom: z.array(Selector),
  firstYear: z.number().nullable(),
  lastYear: z.number().nullable(),
  genres: z.array(z.string()),
  neverPlay: z.array(Selector),
  artistRestMinutes: z.number(),
  songRestMinutes: z.number(),
  chartPeak: z.number().nullable(),
  chartFrom: z.string().nullable(),
  chartTo: z.string().nullable(),
})

export const OnAir = z.object({
  trackId: z.string(),
  leadArtist: z.string(),
  title: z.string(),
  artist: z.string(),
  album: z.string(),
  startsAt: z.string(),
  durationSeconds: z.number(),
})

export const StationResponse = z.object({
  id: z.string(),
  name: z.string(),
  colour: z.string(),
  rules: Rules,
  privateUrl: z.string().nullable(),
  shareUrl: z.string().nullable(),
  onAir: OnAir.nullable(),
  problem: z.string().nullable(),
})

export const PreviewResponse = z.object({
  songCount: z.number(),
  totalSeconds: z.number(),
  samples: z.array(
    z.object({
      title: z.string(),
      artist: z.string(),
      year: z.number().nullable(),
    })
  ),
  artistRestMinutes: z.number(),
  songRestMinutes: z.number(),
  limitsAreShortened: z.boolean(),
})

export const LinkResponse = z.object({ url: z.string() })

export const StationListResponse = z.object({ url: z.string().nullable() })

export type Selector = z.infer<typeof Selector>
export type Rules = z.infer<typeof Rules>
export type OnAir = z.infer<typeof OnAir>
export type Station = z.infer<typeof StationResponse>
export type Preview = z.infer<typeof PreviewResponse>
export type Library = z.infer<typeof LibraryResponse>
export type RuleOptions = z.infer<typeof RuleOptionsResponse>
export type LinkKind = "private" | "share"

export interface StationRequest {
  name: string
  colour: string
  rules: Rules
}

export interface LoginRequest {
  identifier: string
  password: string
}

export interface RegisterRequest {
  username: string
  email: string
  password: string
}

export interface ChangePasswordRequest {
  currentPassword: string
  newPassword: string
}

export interface ConnectLibraryRequest {
  address: string
  username: string
  password: string
}

export interface LibrarySettingsRequest {
  countsPlays?: boolean
  publishesStations?: boolean
}
