# Axum backend template

Plantilla mínima de backend con Axum y Tokio. Incluye una ruta de bienvenida (`/`) y un endpoint de estado (`/health`).

## Ejecutar

Instala Rust y Cargo desde [rustup.rs](https://rustup.rs/) y luego ejecuta:

```sh
cargo run
```

El servidor escucha en `127.0.0.1:3000`. Para comprobarlo:

```sh
curl http://127.0.0.1:3000/
curl http://127.0.0.1:3000/health
```

Configura el nivel de logs con la variable `RUST_LOG`, por ejemplo `RUST_LOG=info cargo run`.
