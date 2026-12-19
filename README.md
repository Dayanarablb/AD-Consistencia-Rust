# Pharmacy Rx — API transaccional con Rust y PostgreSQL

Servicio REST construido con Rust/Axum que gestiona prescripciones médicas y demuestra transacciones ACID, patrones de diseño y un frontend claro servido por la propia aplicación.

## 1. Tecnología utilizada

| Capa | Tecnología |
|---|---|
| Lenguaje | Rust 2021 |
| Runtime asíncrono | Tokio (`features = ["full"]`) |
| Servidor HTTP | Axum 0.7 |
| Archivos estáticos | tower-http 0.5 (`fs`) |
| Base de datos | PostgreSQL 15 |
| Acceso a datos | SQLx 0.8 (`runtime-tokio`, `postgres`, `chrono`, `uuid`, `migrate`) |
| Configuración | dotenvy 0.15 |
| Serialización | serde / serde_json |
| Logging | tracing / tracing-subscriber |
| Errores | anyhow |
| Contenedores | Docker + Docker Compose v2 |
| Cliente probado | Postman / Thunder Client (opcional) |

Patrones implementados: **Proxy** (validación y logging), **Observer** (`LogObserver` y `AuditObserver`), **Adapter** (proveedor externo simulado) y **Circuit Breaker** (estados `CLOSED`, `OPEN`, `HALF_OPEN`).

## 2. Requisitos

- Rust stable (compatible con edición 2021). Verificar con `rustc --version` y `cargo --version`.
- Docker Desktop con Docker Compose v2. Verificar con `docker --version` y `docker compose version`.
- Terminal PowerShell, bash o equivalente.
- Postman o Thunder Client para ejecutar las peticiones (opcional; también se pueden usar `curl`/`curl.exe`).
- Puerto libre **3000** para la aplicación y puerto **5433** para PostgreSQL.

> El proyecto usa el puerto de host `5433` porque `5432` suele estar ocupado por una instalación local de PostgreSQL. No cambiar este valor salvo que se actualice también `.env`.

## 3. Base de datos utilizada

- Motor: **PostgreSQL 15** en el contenedor `pharmacy-rust-tx-db-1`.
- Base de datos: `pharmacy_db`.
- Usuario/clave: `postgres` / `postgres`.
- Conexión desde el host: `localhost:5433` (dentro del contenedor escucha `5432`).
- Volumen persistente: `pharmacy-rust-tx_pgdata`.
- Script de arranque: `init.sql`, montado en `/docker-entrypoint-initdb.d/init.sql`.

`init.sql` crea el esquema y carga los datos semilla:

| Tabla | Registros semilla |
|---|---:|
| `medications` | 11 |
| `patients` | 17 |
| `pharmacies` | 3 |
| `prescribers` | 3 |
| `prescriptions` | 34 |

Tablas principales: `patients`, `medications`, `pharmacies`, `prescribers` y `prescriptions`, con claves foráneas desde `prescriptions` hacia las otras cuatro.

## 4. Variables de entorno necesarias

El repositorio incluye la plantilla `.env.example`. Copiarla como `.env` en la raíz del proyecto:

```powershell
Copy-Item .env.example .env
```

Contenido resultante:

```dotenv
DATABASE_URL=postgres://postgres:postgres@localhost:5433/pharmacy_db
```

- `DATABASE_URL`: obligatoria. La aplicación termina con `DATABASE_URL must be set` si no existe.
- `RUST_LOG=info`: opcional. Activa los mensajes de tracing del Proxy, Observers y Circuit Breaker.

`.env` está excluido del repositorio mediante `.gitignore`; solo se versiona `.env.example`. No hay claves API, tokens ni secretos adicionales.

## 5. Procedimiento de instalación

Desde la carpeta raíz del proyecto:

```powershell
cargo build
docker compose up -d
docker compose ps
```

`docker compose up -d` crea el contenedor y, la primera vez, ejecuta `init.sql`. Si el volumen ya existía, PostgreSQL conserva los datos anteriores; para empezar limpio consulta la sección de restauración.

Verificar la carga inicial:

```powershell
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db -c "SELECT count(*) FROM prescriptions;"
```

Debe devolver `34` en una base recién creada.

## 6. Procedimiento para restaurar la base

### Opción A — Reinicio completo (recomendada)

Elimina el volumen, lo recrea y vuelve a ejecutar `init.sql`:

```powershell
docker compose down -v
docker compose up -d
docker compose ps
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db -c "SELECT count(*) FROM prescriptions;"
```

Resultado esperado: `34`.

> `init.sql` solo se ejecuta cuando el volumen se crea por primera vez; por eso es necesario `down -v`.

### Opción B — Restaurar solo los datos, conservando el volumen

```powershell
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db -c "TRUNCATE TABLE prescriptions, medications, patients, pharmacies, prescribers RESTART IDENTITY CASCADE;"
Get-Content sample_data.sql | docker exec -i pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db
```

Verificar nuevamente con el `SELECT count(*)` anterior.

## 7. Procedimiento para ejecutar el proyecto

Con PostgreSQL levantado:

```powershell
cargo run
```

La terminal debe mostrar:

```text
Server running on port 3000
```

Abrir en el navegador:

```text
http://localhost:3000
```

El frontend sirve el dashboard, la tabla de prescripciones y las vistas de pacientes y medicamentos. La API base es:

```text
http://localhost:3000
```

Rutas principales:

| Método | Ruta | Descripción |
|---|---|---|
| `GET` | `/` | Entrega del frontend |
| `GET` | `/prescriptions` | Lista todas las prescripciones |
| `GET` | `/prescriptions/:id` | Obtiene una prescripción |
| `POST` | `/prescriptions` | Crea una prescripción |
| `PUT` | `/prescriptions/:id` | Actualiza una prescripción |
| `DELETE` | `/prescriptions/:id` | Elimina una prescripción |
| `POST` | `/prescriptions?simulate_error=true` | Fuerza un ROLLBACK |
| `POST` | `/prescriptions/concurrent` | Prueba de concurrencia |
| `GET` | `/patients` | Lista pacientes |
| `GET` | `/medications` | Lista medicamentos |
| `GET` | `/prescriptions/availability/:medication_id` | Prueba Circuit Breaker / Adapter |

También está disponible la colección `Pharmacy_API_Postman_Collection.json` para importar en Postman.

Para comprobar durabilidad, reiniciar solo la base sin detener la aplicación:

```powershell
docker compose restart db
```

Luego repetir `GET http://localhost:3000/prescriptions`: los registros confirmados siguen disponibles.

## 8. Credenciales de prueba

La API usa autenticación por cabecera `x-api-key` (no hay login interactivo).

| Credencial | Permisos | Uso |
|---|---|---|
| `pharmacy-admin` | Lectura y escritura | Por defecto en la colección de Postman y en el frontend |
| `pharmacy-readonly` | Solo `GET` | Probar el escenario `403 FORBIDDEN` |

Ejemplo:

```powershell
curl.exe -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions"
```

Sin la cabecera, la respuesta es `401 UNAUTHORIZED`. Con `pharmacy-readonly` en `POST`, `PUT` o `DELETE`, la respuesta es `403 FORBIDDEN`.

- Usuario de PostgreSQL: `postgres` / `postgres`.
- Datos semilla útiles:
  - `patient_id = 1` → John Smith.
  - `medication_id = 3` → Amoxicilina (`Amoxil`).
  - `medication_id = 10` → par libre para pruebas de rollback con `patient_id = 1`.
  - `prescriber_id = 1` → Sarah Miller.
  - `pharmacy_id = 1` → CVS.
- Un paciente inexistente para probar consistencia: `patient_id = 9999`.

## 9. Cómo provocar el error de ROLLBACK

Enviar un `POST` con el parámetro `simulate_error=true` y una credencial de administrador:

```http
POST http://localhost:3000/prescriptions?simulate_error=true
x-api-key: pharmacy-admin
Content-Type: application/json
```

```json
{
  "patient_id": 1,
  "medication_id": 10,
  "directions": "Prueba de rollback",
  "quantity": 10,
  "fill_date": "2026-11-23",
  "prescriber_id": 1,
  "pharmacy_id": 1,
  "days_supply": 10,
  "refills_remaining": 0
}
```

Con `curl.exe`:

```powershell
curl.exe -i -X POST "http://localhost:3000/prescriptions?simulate_error=true" -H "x-api-key: pharmacy-admin" -H "Content-Type: application/json" -d '{"patient_id":1,"medication_id":10,"directions":"Prueba de rollback","quantity":10,"fill_date":"2026-11-23","prescriber_id":1,"pharmacy_id":1,"days_supply":10,"refills_remaining":0}'
```

Respuesta esperada: **500 Internal Server Error** con el cuerpo:

```json
{
  "status": 500,
  "code": "TRANSACTION_ROLLBACK",
  "message": "La operación fue revertida; no se guardaron cambios.",
  "requestId": "..."
}
```

El conteo de filas no cambia:

```powershell
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db -c "SELECT count(*) FROM prescriptions;"
```

Si devuelve un error de duplicado en vez del rollback, el par paciente-medicamento ya existe: usa otro par libre o restaura la base.

## 10. Cómo probar el Circuit Breaker

Llamar cuatro veces seguidas a:

```http
GET http://localhost:3000/prescriptions/availability/1
x-api-key: pharmacy-admin
```

```powershell
1..4 | ForEach-Object { curl.exe -s -i -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions/availability/1" }
```

Comportamiento esperado:

1. Tres respuestas **503** con `Servicio externo no disponible (intento 1..3) (circuito CLOSED)`.
2. La cuarta respuesta **503** con `CircuitBreaker OPEN: llamada rechazada sin contactar al adaptador (circuito OPEN)`.

Esperar 10 segundos y repetir:

```powershell
Start-Sleep -Seconds 10
curl.exe -s -i -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions/availability/1"
```

Debe devolver **200 OK**, por ejemplo:

```json
{"circuit":"OPEN","available":true}
```

La llamada siguiente devuelve `{"circuit":"CLOSED","available":true}`.

Para probar los errores de dependencia:

```powershell
curl.exe -s -i -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions/availability/1?simulate_invalid=true"
curl.exe -s -i -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions/availability/3?simulate_timeout=true"
```

El primero responde `502 UPSTREAM_INVALID_RESPONSE` y el segundo `504 UPSTREAM_TIMEOUT`.

## 11. Cómo ejecutar la prueba concurrente

La prueba lanza dos inserciones simultáneas con el **mismo par paciente-medicamento**; una se confirma y la otra se rechaza.

```http
POST http://localhost:3000/prescriptions/concurrent
x-api-key: pharmacy-admin
Content-Type: application/json
```

```json
{
  "patient_id": 1,
  "medication_id": 8,
  "directions": "Inserción concurrente",
  "quantity": 15,
  "fill_date": "2026-11-23",
  "prescriber_id": 1,
  "pharmacy_id": 1,
  "days_supply": 15,
  "refills_remaining": 1
}
```

```powershell
curl.exe -i -X POST "http://localhost:3000/prescriptions/concurrent" -H "x-api-key: pharmacy-admin" -H "Content-Type: application/json" -d '{"patient_id":1,"medication_id":8,"directions":"Insercion concurrente","quantity":15,"fill_date":"2026-11-23","prescriber_id":1,"pharmacy_id":1,"days_supply":15,"refills_remaining":1}'
```

Resultado esperado:

- Estado HTTP **201 Created**.
- Log en la terminal: `Concurrencia: 1 prescripción(es) creada(s), 1 rechazada(s)`.
- Solo **una** fila nueva en la base.

Si el par ya existe, la respuesta es **409 Conflict** con el mensaje de duplicado. Verificar con:

```powershell
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db -c "SELECT count(*) FROM prescriptions WHERE patient_id = 1 AND medication_id = 8;"
```

Para limpiar esa fila de prueba:

```powershell
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db -c "DELETE FROM prescriptions WHERE patient_id = 1 AND medication_id = 8;"
```

## 12. Respaldo obligatorio de PostgreSQL

Se generaron dos respaldos con `pg_dump`, ubicados en la raíz del proyecto:

| Archivo | Formato | Contenido |
|---|---|---|
| `BD_BautistaBravoDayanaraLisseth.backup` | Personalizado (`-Fc`) | Estructura, tablas, relaciones, restricciones y datos |
| `BD_BautistaBravoDayanaraLisseth.sql` | SQL plano (`-Fp`) | Los mismos objetos y datos en texto ejecutable |

> Los archivos ya usan el formato solicitado `BD_ApellidosNombres`: apellidos **Bautista Bravo** y nombres **Dayanara Lisseth**.

El respaldo entregado incluye los datos de la demostración, no solo los 34 registros semilla:

| Tabla | Filas en el respaldo |
|---|---:|
| `prescriptions` | 38 |
| `patients` | 17 |
| `medications` | 11 |
| `pharmacies` | 3 |
| `prescribers` | 3 |

También incluye **9 restricciones** verificadas tras la restauración: 5 llaves primarias y 4 llaves foráneas (`prescriptions_patient_id_fkey`, `prescriptions_medication_id_fkey`, `fk_pharmacy`, `fk_prescriber`).

### Regenerar los respaldos desde Docker

Se usa `cmd /c` para que la redirección del formato binario no sea alterada por PowerShell:

```powershell
cmd /c "docker exec pharmacy-rust-tx-db-1 pg_dump -U postgres -Fc pharmacy_db > BD_BautistaBravoDayanaraLisseth.backup"
cmd /c "docker exec pharmacy-rust-tx-db-1 pg_dump -U postgres -Fp pharmacy_db > BD_BautistaBravoDayanaraLisseth.sql"
```

### Restaurar dentro del contenedor

Opción no destructiva: crear una base temporal y restaurar allí.

```powershell
docker cp BD_BautistaBravoDayanaraLisseth.backup pharmacy-rust-tx-db-1:/tmp/BD_BautistaBravoDayanaraLisseth.backup
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d postgres -c "CREATE DATABASE pharmacy_db_restore;"
docker exec pharmacy-rust-tx-db-1 pg_restore -U postgres -d pharmacy_db_restore /tmp/BD_BautistaBravoDayanaraLisseth.backup
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db_restore -c "SELECT count(*) FROM prescriptions;"
```

Opción sobre la base principal (destructiva): detener `cargo run` antes de ejecutar.

```powershell
docker exec pharmacy-rust-tx-db-1 pg_restore -U postgres -d pharmacy_db --clean --if-exists /tmp/BD_BautistaBravoDayanaraLisseth.backup
```

Para usar la versión SQL en lugar del `.backup`:

```powershell
docker cp BD_BautistaBravoDayanaraLisseth.sql pharmacy-rust-tx-db-1:/tmp/BD_BautistaBravoDayanaraLisseth.sql
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db_restore -f /tmp/BD_BautistaBravoDayanaraLisseth.sql
```

### Restaurar desde el host

Requiere tener `pg_restore` y `psql` instalados en la máquina. La contraseña es `postgres`.

```powershell
pg_restore -U postgres -h localhost -p 5433 -d pharmacy_db BD_BautistaBravoDayanaraLisseth.backup
psql -U postgres -h localhost -p 5433 -d pharmacy_db -f BD_BautistaBravoDayanaraLisseth.sql
```

### Verificación de la restauración

```powershell
docker exec pharmacy-rust-tx-db-1 psql -U postgres -d pharmacy_db_restore -c "SELECT conname, contype FROM pg_constraint WHERE connamespace = 'public'::regnamespace ORDER BY conname;"
```

Deben aparecer las 5 llaves primarias y las 4 llaves foráneas. Para inspeccionar el contenido del respaldo sin restaurarlo:

```powershell
docker cp BD_BautistaBravoDayanaraLisseth.backup pharmacy-rust-tx-db-1:/tmp/BD_BautistaBravoDayanaraLisseth.backup
docker exec pharmacy-rust-tx-db-1 pg_restore -l /tmp/BD_BautistaBravoDayanaraLisseth.backup
```

## 13. Publicación en GitHub

El archivo `.gitignore` excluye deliberadamente:

| Elemento | Motivo |
|---|---|
| `target/` | Artefactos generados por `cargo build`; se regeneran automáticamente y son muy pesados. |
| `.env` | Configuración local con credenciales; nunca se versiona. Se sube únicamente `.env.example`. |
| `INFORME.md` | Documento de entrega/PDF, no forma parte del código ejecutable. |
| `CODIGOS_INFORME.md` | Fragmentos para el informe, no código fuente del proyecto. |
| `*.out`, `*.err`, `*.log` | Logs temporales de pruebas. |
| `.idea/`, `.vscode/`, `.DS_Store`, `Thumbs.db` | Archivos de IDE y sistema operativo. |

Sí se versiona:

- `README.md`, `.gitignore`, `.env.example`.
- `Cargo.toml`, `Cargo.lock`, `docker-compose.yml`.
- `src/**` y `static/**`.
- `init.sql`, `schema.sql`, `sample_data.sql`, `analysis_queries.sql`.
- `Pharmacy_API_Postman_Collection.json`.
- `GUIA_LABORATORIO_GESTION_ERRORES.md`, `INFORME_GESTION_ERRORES.md` y `CODIGOS_GESTION_ERRORES.md`.
- `BD_BautistaBravoDayanaraLisseth.backup` y `BD_BautistaBravoDayanaraLisseth.sql` (respaldos exigidos).

Para verificar qué archivos serán ignorados antes de subir:

```powershell
git check-ignore -v target .env INFORME.md CODIGOS_INFORME.md
```

Comandos para publicar el proyecto (ejecutar desde la raíz):

```powershell
git init
git add .
git status
git commit -m "Initial commit: Pharmacy Rx API with Axum and PostgreSQL"
git branch -M main
git remote add origin https://github.com/TU_USUARIO/TU_REPOSITORIO.git
git push -u origin main
```

Si el repositorio remoto ya contiene un `README.md` creado por GitHub, ejecuta antes del `push`:

```powershell
git pull origin main --allow-unrelated-histories
```

Después de clonar el repositorio en otra máquina, el primer paso es `Copy-Item .env.example .env` y luego seguir la sección 5.

## 14. Gestión de errores en servicios

La API responde todos los fallos con el contrato:

```json
{
  "status": 409,
  "code": "BUSINESS_CONFLICT",
  "message": "Ya existe una prescripción para este paciente y medicamento.",
  "requestId": "97a39b74-436e-44ba-9703-854268e2e0df"
}
```

La cabecera `x-request-id` contiene el mismo UUID y permite localizar el detalle técnico en los logs de `cargo run`. El detalle interno nunca se envía en el cuerpo de la respuesta.

### Matriz rápida

| HTTP | `code` | Cómo provocarlo |
|---:|---|---|
| 400 | `VALIDATION_ERROR` | `GET /prescriptions/0` |
| 401 | `UNAUTHORIZED` | `GET /prescriptions` sin `x-api-key` |
| 403 | `FORBIDDEN` | `POST /prescriptions` con `x-api-key: pharmacy-readonly` |
| 404 | `NOT_FOUND` | `GET /prescriptions/999999` |
| 409 | `BUSINESS_CONFLICT` | Crear paciente 1 / medicamento 3 |
| 429 | `RATE_LIMITED` | `GET /prescriptions?rate_limit_test=true` |
| 500 | `TRANSACTION_ROLLBACK` | `POST /prescriptions?simulate_error=true` |
| 500 | `INTERNAL_ERROR` | `POST /prescriptions?simulate_unexpected=true` |
| 502 | `UPSTREAM_INVALID_RESPONSE` | `GET /prescriptions/availability/1?simulate_invalid=true` |
| 503 | `SERVICE_UNAVAILABLE` | `GET /prescriptions/availability/2` |
| 503 | `DATABASE_UNAVAILABLE` | `docker compose stop db` y luego `GET /patients` |
| 504 | `UPSTREAM_TIMEOUT` | `GET /prescriptions/availability/3?simulate_timeout=true` |

Ejemplo de validación:

```powershell
curl.exe -i -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions/0"
```

Ejemplo de límite de peticiones:

```powershell
curl.exe -i -H "x-api-key: pharmacy-admin" "http://localhost:3000/prescriptions?rate_limit_test=true"
```

Debe incluir `retry-after: 60`.

Tras detener la base, reiniciarla siempre con:

```powershell
docker compose start db
```

La guía con el formato IEEE y el orden de capturas desde la Figura 1 está en `GUIA_LABORATORIO_GESTION_ERRORES.md`. Los fragmentos para pegar en cada código están en `CODIGOS_GESTION_ERRORES.md`.

## 12. Token-based authentication (current implementation)

This version adds authentication and authorization to the existing project:

- **Local JWT (HS256)** signed by the backend for local login/register.
- **Google OAuth 2.0 / OIDC** with state, nonce validation, and id_token verification (Google JWKS).
- **GitHub OAuth 2.0** with state, code exchange, profile/email lookup, and local session.
- **Auth0** as an external provider (RS256, JWKS/iss/ud/xp validation).
- **Protected endpoints** via Authorization: Bearer <token> (and session cookie), with legacy x-api-key support.

### Environment variables

Configure .env from .env.example (do not commit .env):

`nv
JWT_SECRET=...
JWT_ISSUER=pharmacy-rust-tx
JWT_AUDIENCE=pharmacy-rust-tx-api
JWT_EXPIRATION_SECS=3600
OAUTH_STATE_SECRET=...
GOOGLE_CLIENT_ID=...
GOOGLE_CLIENT_SECRET=...
GOOGLE_REDIRECT_URI=http://localhost:3000/auth/google/callback
GITHUB_CLIENT_ID=...
GITHUB_CLIENT_SECRET=...
GITHUB_REDIRECT_URI=http://localhost:3000/auth/github/callback
AUTH0_DOMAIN=...
AUTH0_CLIENT_ID=...
AUTH0_CLIENT_SECRET=...
AUTH0_AUDIENCE=...
AUTH0_REDIRECT_URI=http://localhost:3000/auth/auth0/callback
`

### Authentication endpoints

- POST /auth/register / POST /auth/login (local, returns JWT)
- GET /auth/me / POST /auth/logout
- POST /auth/token/inspect (decodes without verification and verifies signature/claims)
- GET /auth/google/login + /auth/google/callback
- GET /auth/github/login + /auth/github/callback
- GET /auth/auth0/login + /auth/auth0/callback
- Protected resources: GET /api/profile (authenticated), GET /api/admin/report (dmin role)

### Quick test (PowerShell)

```powershell
$body = @{ email = "demo@example.com"; password = "Password123!"; name = "Demo User" } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "http://localhost:3000/auth/register" -ContentType "application/json" -Body $body

$login = @{ email = "demo@example.com"; password = "Password123!" } | ConvertTo-Json
$res = Invoke-RestMethod -Method Post -Uri "http://localhost:3000/auth/login" -ContentType "application/json" -Body $login
curl.exe -i "http://localhost:3000/api/profile" -H "Authorization: Bearer $($res.access_token)"
```

The frontend at http://localhost:3000/ includes sign-in buttons (Google/GitHub/Auth0 and local), shows the authenticated profile, and supports sign-out.

