import axios, { AxiosError } from "axios"
import type { InternalAxiosRequestConfig } from "axios"
import { z } from "zod"
import {
  ErrorResponse,
  LibraryResponse,
  LinkResponse,
  OnAir,
  PreviewResponse,
  RefreshedResponse,
  RuleOptionsResponse,
  ServerResponse,
  SignedInResponse,
  StationListResponse,
  StationResponse,
  UserResponse,
} from "./schema"
import {
  accessToken,
  forgetSession,
  refreshToken as storedRefreshToken,
  rememberSession,
} from "./session"
import type {
  ChangePasswordRequest,
  ConnectLibraryRequest,
  LibrarySettingsRequest,
  LinkKind,
  LoginRequest,
  RegisterRequest,
  Rules,
  StationRequest,
} from "./schema"

const LOGIN_PATH = "/api/v1/auth/login"

const api = axios.create()

api.interceptors.request.use((config) => {
  const token = accessToken()
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
  }
  return config
})

type RetriableConfig = InternalAxiosRequestConfig & {
  retriedAfterRefresh?: true
}

let refreshPromise: Promise<boolean> | null = null

async function tryRefreshToken(): Promise<boolean> {
  const refreshToken = storedRefreshToken()
  if (!refreshToken) return false

  try {
    const { data } = await axios.post("/api/v1/auth/refresh", { refreshToken })
    rememberSession(RefreshedResponse.parse(data))
    return true
  } catch {
    return false
  }
}

function abandonSession(): void {
  forgetSession()
  window.location.href = "/login"
}

api.interceptors.response.use(undefined, async (error: AxiosError) => {
  const original = error.config as RetriableConfig | undefined
  if (error.response?.status !== 401 || !original) throw error
  if (original.url === LOGIN_PATH || original.retriedAfterRefresh) throw error

  if (!refreshPromise) {
    refreshPromise = tryRefreshToken().finally(() => {
      refreshPromise = null
    })
  }

  const refreshed = await refreshPromise
  if (!refreshed) {
    abandonSession()
    throw error
  }

  original.retriedAfterRefresh = true
  return api(original)
})

export class ApiError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string
  ) {
    super(message)
    this.name = "ApiError"
  }
}

function handleError(err: unknown): never {
  if (err instanceof AxiosError && err.response) {
    const parsed = ErrorResponse.safeParse(err.response.data)
    throw new ApiError(
      err.response.status,
      parsed.success ? parsed.data.error.code : "UNKNOWN",
      parsed.success
        ? parsed.data.error.message
        : `Request failed: ${err.response.status}`
    )
  }
  throw err
}

async function request<T>(
  method: "get" | "post" | "put" | "patch" | "delete",
  path: string,
  schema: z.ZodType<T>,
  data?: unknown,
  params?: Record<string, string | number | undefined>
): Promise<T> {
  try {
    const res = await api.request({ method, url: path, data, params })
    return schema.parse(res.data)
  } catch (err) {
    return handleError(err)
  }
}

async function requestVoid(
  method: "post" | "put" | "patch" | "delete",
  path: string,
  data?: unknown
): Promise<void> {
  try {
    await api.request({ method, url: path, data })
  } catch (err) {
    handleError(err)
  }
}

export const server = {
  info: () => request("get", "/api/v1/server", ServerResponse),
}

export const auth = {
  login: (body: LoginRequest) =>
    request("post", LOGIN_PATH, SignedInResponse, body),
  register: (body: RegisterRequest) =>
    request("post", "/api/v1/users/register", UserResponse, body),
  logout: (refreshToken: string) =>
    requestVoid("post", "/api/v1/auth/logout", { refreshToken }),
}

export const users = {
  me: () => request("get", "/api/v1/users/me", UserResponse),
  changePassword: (body: ChangePasswordRequest) =>
    requestVoid("patch", "/api/v1/users/me/password", body),
}

export const library = {
  get: () => request("get", "/api/v1/library", LibraryResponse),
  connect: (body: ConnectLibraryRequest) =>
    request("put", "/api/v1/library", LibraryResponse, body),
  refresh: () => request("post", "/api/v1/library/refresh", LibraryResponse),
  change: (body: LibrarySettingsRequest) =>
    request("patch", "/api/v1/library/settings", LibraryResponse, body),
  options: () => request("get", "/api/v1/library/options", RuleOptionsResponse),
  disconnect: () => requestVoid("delete", "/api/v1/library"),
  favourites: () =>
    request("get", "/api/v1/library/favourites", z.array(z.string())),
  markFavourite: (trackId: string, isFavourite: boolean) =>
    requestVoid(
      isFavourite ? "put" : "delete",
      `/api/v1/library/favourites/${encodeURIComponent(trackId)}`
    ),
}

export const stations = {
  list: () => request("get", "/api/v1/stations", StationResponse.array()),
  get: (id: string) =>
    request("get", `/api/v1/stations/${id}`, StationResponse),
  history: (id: string) =>
    request("get", `/api/v1/stations/${id}/history`, OnAir.array()),
  create: (body: StationRequest) =>
    request("post", "/api/v1/stations", StationResponse, body),
  update: (id: string, body: StationRequest) =>
    request("put", `/api/v1/stations/${id}`, StationResponse, body),
  remove: (id: string) => requestVoid("delete", `/api/v1/stations/${id}`),
  preview: (rules: Rules) =>
    request("post", "/api/v1/stations/preview", PreviewResponse, rules),
  replaceLink: (id: string, kind: LinkKind) =>
    request("post", `/api/v1/stations/${id}/links/${kind}`, LinkResponse),
}

export const stationList = {
  link: () => request("get", "/api/v1/station-list", StationListResponse),
  replaceLink: () => request("post", "/api/v1/station-list", LinkResponse),
}
