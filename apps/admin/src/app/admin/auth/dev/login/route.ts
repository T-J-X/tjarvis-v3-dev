import { proxyRustRequest } from "@/lib/rust-proxy";

const DEV_LOGIN_LOG_PREFIX = "[admin-dev-login]";
const DEV_LOGIN_ENV_PREFIX = "[admin-startup]";
const DEV_LOGIN_ENV_REPORT = {
  hasUsername: Boolean(process.env.TJARVIS_ADMIN_DEV_LOGIN_USERNAME?.trim()),
  hasPassword: Boolean(process.env.TJARVIS_ADMIN_DEV_LOGIN_PASSWORD?.trim()),
  usernameLength: (process.env.TJARVIS_ADMIN_DEV_LOGIN_USERNAME ?? "").trim().length,
  passwordLength: (process.env.TJARVIS_ADMIN_DEV_LOGIN_PASSWORD ?? "").trim().length,
};

console.info(`${DEV_LOGIN_ENV_PREFIX} environment`, {
  ...DEV_LOGIN_ENV_REPORT,
  configured: DEV_LOGIN_ENV_REPORT.hasUsername && DEV_LOGIN_ENV_REPORT.hasPassword,
  timestamp: new Date().toISOString(),
});

function redactDevLoginValue(value: string) {
  const trimmed = value.trim();
  if (!trimmed) {
    return "<empty>";
  }

  if (trimmed.length <= 4) {
    return "*".repeat(trimmed.length);
  }

  return `${trimmed.slice(0, 2)}...${trimmed.slice(-2)}`;
}

function logDevLoginAttempt(
  reason: string,
  details: Record<string, string | number | boolean>,
  level: "info" | "warn" = "info",
) {
  const writer = level === "warn" ? console.warn : console.info;
  writer(`${DEV_LOGIN_LOG_PREFIX} ${reason}`, {
    ...details,
    timestamp: new Date().toISOString(),
  });
}

function buildDevLoginErrorUrl(params: URLSearchParams) {
  const query = new URLSearchParams();
  params.forEach((value, key) => {
    if (value) {
      query.set(key, value);
    }
  });
  query.set("error", "dev");
  return `/admin/login?${query.toString()}`;
}

function publicOriginFromRequest(request: Request) {
  const forwardedHost = request.headers.get("x-forwarded-host");
  const forwardedProto = request.headers.get("x-forwarded-proto");
  const referer = request.headers.get("referer");
  const refererHost = referer
    ? (() => {
        try {
          return new URL(referer).host;
        } catch {
          return null;
        }
      })()
    : null;
  const host = forwardedHost ?? refererHost ?? request.headers.get("host");
  const protocol =
    (forwardedProto && forwardedProto.includes(":")
      ? forwardedProto.replace(/:$/, "")
      : forwardedProto) ??
    (host ? (referer ? "https" : new URL(request.url).protocol.replace(/:$/, "")) : "https");

  if (!host) {
    return new URL(request.url).origin;
  }

  return `${protocol}://${host}`;
}

function devLoginFailureRedirect(params: URLSearchParams) {
  return new Response(null, {
    status: 303,
    headers: {
      location: buildDevLoginErrorUrl(params),
      "cache-control": "no-store",
    },
  });
}

function normalizeAdminRedirect(location: string, request: Request) {
  if (!location) {
    return "";
  }

  let parsed: URL;
  try {
    parsed = new URL(location, request.url);
  } catch {
    return "";
  }

  const nextHost = publicOriginFromRequest(request);
  const publicHost = new URL(nextHost);
  const isLoopback =
    parsed.hostname === "localhost" ||
    parsed.hostname === "127.0.0.1" ||
    parsed.hostname === "::1";

  if (!parsed.pathname.startsWith("/admin")) {
    return "";
  }

  if (isLoopback || parsed.origin !== publicHost.origin) {
    return `${publicHost.origin}${parsed.pathname}${parsed.search}${parsed.hash}`;
  }

  if (
    parsed.protocol === publicHost.protocol &&
    parsed.host === publicHost.host
  ) {
    return `${parsed.pathname}${parsed.search}${parsed.hash}`;
  }

  return `${parsed.pathname}${parsed.search}${parsed.hash}`;
}

function normalizeRedirectLocation(response: Response, request: Request) {
  const location = response.headers.get("location");
  if (!location) {
    return response;
  }

  let parsed: URL;
  try {
    parsed = new URL(location, request.url);
  } catch {
    return response;
  }

  if (parsed.pathname.startsWith("/admin")) {
    const nextHeaders = new Headers(response.headers);
    const normalized = normalizeAdminRedirect(location, request);
    if (normalized) {
      nextHeaders.set("location", normalized);
    } else {
      nextHeaders.set("location", `${parsed.pathname}${parsed.search}${parsed.hash}`);
    }
    return new Response(response.body, {
      status: response.status,
      statusText: response.statusText,
      headers: nextHeaders,
    });
  }

  return response;
}

function trimOrEmpty(value?: string | null) {
  return value?.trim() ?? "";
}

function extractSearchValue(value: string | null) {
  return trimOrEmpty(value);
}

function extractUrlParam(url: URL, key: string, fallbackKeys: string[] = []) {
  const value = url.searchParams.get(key) ?? "";
  if (value) {
    return trimOrEmpty(value);
  }

  for (const fallback of fallbackKeys) {
    const fallbackValue = url.searchParams.get(fallback);
    if (fallbackValue) {
      return trimOrEmpty(fallbackValue);
    }
  }

  return "";
}

async function parseDevLoginPayload(request: Request) {
  const contentType = request.headers.get("content-type") ?? "";
  const params = new URLSearchParams();

  if (contentType.includes("application/x-www-form-urlencoded")) {
    const bodyText = await request.clone().text();
    const body = new URLSearchParams(bodyText);
    body.forEach((value, key) => {
      if (!params.has(key)) {
        params.set(key, value);
      }
    });
  } else {
    try {
      const form = await request.formData();
      for (const [key, value] of form.entries()) {
        if (typeof value === "string" && !params.has(key)) {
          params.set(key, value);
        }
      }
    } catch {
      const bodyText = await request.clone().text();
      const fallback = new URLSearchParams(bodyText);
      fallback.forEach((value, key) => {
        if (!params.has(key)) {
          params.set(key, value);
        }
      });
    }
  }

  // fallback pass for odd request/content-type combinations
  if (params.size === 0) {
    const bodyText = await request.clone().text();
    const fallback = new URLSearchParams(bodyText);
    fallback.forEach((value, key) => {
      if (!params.has(key)) {
        params.set(key, value);
      }
    });
  }

  return {
    username: trimOrEmpty(params.get("username") || params.get("dev_username")),
    password: trimOrEmpty(params.get("password") || params.get("dev_password")),
    guild_id: trimOrEmpty(params.get("guild_id")),
    return_to: trimOrEmpty(params.get("return_to")),
  };
}

export async function GET(request: Request) {
  const requestUrl = new URL(request.url);
  const hasDevCredentialsInQuery =
    requestUrl.searchParams.has("username") || requestUrl.searchParams.has("password");

  if (hasDevCredentialsInQuery) {
    const fallbackParams = new URLSearchParams();
    const guildId = extractUrlParam(requestUrl, "guild_id");
    const returnTo = extractUrlParam(requestUrl, "return_to");

    if (guildId) fallbackParams.set("guild_id", guildId);
    if (returnTo) fallbackParams.set("return_to", returnTo);

    return devLoginFailureRedirect(fallbackParams);
  }

  return proxyRustRequest(request, "admin/auth/dev/login");
}

export async function POST(request: Request) {
  const payload = await parseDevLoginPayload(request);
  const username = extractSearchValue(payload.username);
  const password = extractSearchValue(payload.password);
  const guildId = extractSearchValue(payload.guild_id);
  const returnTo = extractSearchValue(payload.return_to);

  const fallbackParams = new URLSearchParams();
  if (guildId) {
    fallbackParams.set("guild_id", guildId);
  }
  if (returnTo) {
    fallbackParams.set("return_to", returnTo);
  }

  if (!username || !password) {
    logDevLoginAttempt("missing_fields", {
      success: false,
      hasUsername: Boolean(username),
      hasPassword: Boolean(password),
      hasGuildId: Boolean(guildId),
      hasReturnTo: Boolean(returnTo),
    }, "warn");
    return devLoginFailureRedirect(fallbackParams);
  }

  const url = new URL("http://127.0.0.1/admin/auth/dev/login");
  const params = new URLSearchParams();
  if (guildId) {
    params.set("guild_id", guildId);
  }
  if (returnTo) {
    params.set("return_to", returnTo);
  }
  params.set("username", username);
  params.set("password", password);

  const requestToProxy = new Request(`${url.origin}${url.pathname}?${params.toString()}`, {
    method: "GET",
    headers: request.headers,
  });

  const response = await proxyRustRequest(requestToProxy, "admin/auth/dev/login");

  if (response.status === 401) {
    logDevLoginAttempt("invalid_credentials", {
      success: false,
      username: redactDevLoginValue(username),
      guildId: guildId || "",
      returnTo: returnTo || "",
    }, "warn");
    return devLoginFailureRedirect(fallbackParams);
  }

  logDevLoginAttempt("success", {
    success: true,
    username: redactDevLoginValue(username),
    guildId: guildId || "",
    returnTo: returnTo || "",
    status: response.status,
  });

  return normalizeRedirectLocation(response, request);
}
