# axum-backend-temp

Plantilla modular de backend HTTP en **Rust + Axum 0.8 + Tokio**, lista para producción: configuración por entorno, errores JSON tipados, middleware Tower, apagado limpio (`SIGINT`/`SIGTERM`), tests de integración, Docker y CI.

## Endpoints

| Método | Ruta | Respuesta |
| --- | --- | --- |
| `GET` | `/` | Metadatos del servicio (`service`, `version`, `status`) |
| `GET` | `/health` | Estado liveness (`status: "ok"`, `version`, `uptime_secs`) |
| `GET` | `/ready` | Estado readiness (`200 ready` o `503 draining` durante el apagado) |
| `GET` | `/api/v1/info` | Información de entorno, versión y tiempo activo |

Cualquier ruta desconocida devuelve `404` con el formato estándar de `AppError`:

```json
{
  "error": {
    "code": "not_found",
    "message": "Ruta no encontrada."
  }
}
```

## Variables de entorno

Copia `.env.example` a `.env` y ajusta los valores:

- `HOST` (por defecto `127.0.0.1`)
- `PORT` (por defecto `3000`)
- `APP_ENV` (por defecto `development`)
- `CORS_ORIGIN` (`*` o lista separada por comas)
- `REQUEST_TIMEOUT_SECS` (por defecto `30`)
- `LOG_FORMAT` (`compact` o `json`)
- `RUST_LOG` (ej. `info,tower_http=debug`)

## Middleware incluido

- `x-request-id` automático y propagado en respuestas
- Trazas HTTP con `tower-http::trace`
- CORS configurable
- Compresión gzip
- Timeout de peticiones (`408 Request Timeout`)

## Ejecutar y verificar

```bash
cargo run
```

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Docker

```bash
docker build -t axum-backend-temp .
docker run --rm -p 3000:3000 axum-backend-temp
```
