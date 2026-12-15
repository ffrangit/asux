# ASUX: Especificación v0.1

Estado: borrador de fundaciones. Este documento es la fuente de verdad del proyecto. Si el código y este documento discrepan, se corrige uno de los dos en el mismo cambio.

## 1. Qué es

ASUX es una herramienta de línea de comandos, open source y comunitaria, que diagnostica y documenta la compatibilidad de laptops ASUS con Linux.

Responde cuatro preguntas para cualquier usuario:

1. Qué equipo ASUS tengo exactamente.
2. Qué funciona, qué funciona parcialmente y qué falla en mi sistema.
3. Qué problemas conocidos afectan a mi modelo, con fuente y nivel de confianza.
4. Qué puedo hacer al respecto, y con qué riesgo.

El proyecto crece con los aportes de la comunidad: cada usuario puede contribuir datos de su modelo mediante reportes sanitizados.

## 2. Alcance

### En alcance

- Familias ROG y TUF Gaming. Otras familias se evalúan después de v1.0.
- Distros principales: Arch y derivadas, Debian, Ubuntu, Fedora.
- Arquitectura x86_64.
- Diagnóstico de solo lectura, sin privilegios elevados.
- Base de conocimiento por modelo mantenida por la comunidad.

### Fuera de alcance

- Reemplazar o duplicar asusctl, supergfxctl u otras herramientas existentes. ASUX las detecta, las diagnostica y las recomienda.
- Modificar el sistema automáticamente. Ningún comando de v0.x escribe fuera de su propio directorio de salida.
- Drivers, parches de kernel o firmware.
- GUI. Una TUI se evalúa después de v1.0.
- Soporte para Windows o macOS.

## 3. Principios

1. **Solo lectura por defecto.** Sin root, sin red, sin efectos secundarios.
2. **Honestidad sobre la evidencia.** Cada dato lleva fuente, nivel de confianza y estado de validación. Si no se puede determinar algo, se dice "desconocido"; nunca se asume.
3. **Privacidad por construcción.** Los reportes se arman con lista blanca de campos, no limpiando un volcado completo.
4. **Reproducibilidad.** Toda la detección lee desde una raíz configurable, de modo que cualquier reporte real puede convertirse en un fixture de test.
5. **Útil con datos incompletos.** Un modelo que no está en la base de conocimiento igual recibe información valiosa.
6. **Pocas dependencias.** Cada dependencia nueva se justifica por escrito.
7. **Cambios explicados y reversibles.** Toda recomendación indica riesgo y método de reversión.

## 4. Stack

| Componente | Elección |
| --- | --- |
| Lenguaje | Rust, edición 2024 |
| Toolchain | fijado en `rust-toolchain.toml` |
| CLI | `clap` |
| Serialización | `serde`, `serde_json`, `toml` |
| Esquemas | `schemars` para generar JSON Schema desde los tipos |
| Errores | `thiserror` en librerías, `anyhow` solo en `asux-cli` |
| Tests | `cargo test`, `insta` para snapshots |
| Calidad | `rustfmt`, `clippy -D warnings` |
| Supply chain | `cargo audit`, `cargo deny` |
| CI | GitHub Actions |
| Binario | estático (`x86_64-unknown-linux-musl`) |

Todo crate declara `#![forbid(unsafe_code)]`. Cualquier excepción requiere un ADR.

## 5. Arquitectura

Workspace de Cargo con crates independientes:

| Crate | Responsabilidad |
| --- | --- |
| `asux-core` | Tipos compartidos, `SystemRoot`, resultado de chequeos, errores |
| `asux-detect` | Lectura de hardware y software desde la raíz del sistema |
| `asux-diagnose` | Chequeos individuales sobre lo detectado |
| `asux-report` | Construcción, sanitización y esquema del reporte |
| `asux-knowledge` | Carga, validación y consulta de la base de conocimiento |
| `asux-cli` | Binario `asux`, argumentos y presentación |

Reglas de dependencia: `asux-core` no depende de nada interno. `detect`, `diagnose`, `report` y `knowledge` dependen solo de `core` y, cuando corresponde, entre sí en esa dirección: `detect` → `diagnose` → `report`. `asux-cli` es el único que une todo.

### 5.1 SystemRoot

Toda lectura del sistema pasa por `SystemRoot`, una abstracción sobre una ruta base.

- Por defecto apunta a `/`.
- `--root <ruta>` apunta a un directorio con un volcado de `/sys`, `/proc` y `/etc`.
- Los tests usan fixtures bajo `fixtures/<modelo>/<distro>/`.

Ningún código fuera de `SystemRoot` abre archivos del sistema directamente.

### 5.2 Fuentes de datos permitidas

Lectura directa de archivos en:

- `/sys/class/dmi/id/*`
- `/sys/bus/pci/devices/*`
- `/sys/module/*`
- `/sys/class/power_supply/*`
- `/sys/firmware/acpi/platform_profile*`
- `/proc/version`, `/proc/cpuinfo`
- `/etc/os-release`

Ejecución de procesos externos: prohibida por defecto. La única excepción prevista es consultar el estado de servicios (`systemctl is-active`) para asusctl y supergfxctl, y debe documentarse en un ADR con lista cerrada de comandos y argumentos.

### 5.3 Resultado de un chequeo

Cada chequeo devuelve:

- `id`: identificador estable (por ejemplo `asus-wmi.module-loaded`).
- `status`: `pass`, `warn`, `fail` o `unknown`.
- `evidence`: lo que se leyó, con su origen.
- `explanation`: qué significa, en lenguaje claro.
- `references`: enlaces o identificadores de fuentes, si existen.

`unknown` es un resultado de primera clase. Un chequeo que no puede determinar el estado nunca devuelve `pass`.

## 6. Interfaz de línea de comandos

| Comando | Versión | Descripción |
| --- | --- | --- |
| `asux scan` | v0.1 | Hardware y software detectados |
| `asux diagnose` | v0.2 | Ejecuta los chequeos |
| `asux report` | v0.3 | Genera un reporte sanitizado local |
| `asux compat` | v0.4 | Consulta la base de conocimiento |
| `asux submit` | v0.5 | Envía un reporte (diseño pendiente) |

Opciones globales: `--root <ruta>`, `--json`, `--no-color`.

Códigos de salida: `0` sin problemas, `1` hay chequeos en `warn` o `fail`, `2` error de uso, `3` error interno.

La salida `--json` es estable y está versionada. Los cambios incompatibles suben la versión del esquema.

## 7. Reporte

- Se genera en local; no se sube nada sin una acción explícita del usuario.
- Tiene un campo `schema_version`.
- Se construye con lista blanca. Un campo que no está en la lista blanca no puede aparecer.
- Nunca incluye: números de serie, UUIDs, direcciones MAC, hostname, nombre de usuario, rutas bajo `/home`, direcciones IP, SSID.
- Antes de cualquier envío, el usuario puede ver exactamente qué se enviaría.
- Los tests de sanitización fallan si aparece cualquier identificador de un conjunto de valores canario inyectados en los fixtures.

## 8. Base de conocimiento

Un archivo TOML por entrada, validado contra un esquema generado desde los tipos de Rust.

Estructura:

```
knowledge/
  models/
  issues/
  tweaks/
  schemas/
```

Campos obligatorios de toda entrada:

- `id`
- `summary`
- `models_affected`
- `kernel_range` y `distros` cuando aplique
- `sources`
- `confidence`: `high`, `medium` o `low`
- `validation`: `confirmed`, `reported` o `unverified`
- `risk` y `revert` en toda entrada de tipo tweak

Reglas:

- Una entrada sin fuente no se acepta.
- Una entrada `unverified` se muestra siempre marcada como tal.
- La CI valida el esquema de todos los archivos.
- Los datos se publican bajo CC BY 4.0.

## 9. Contribución

Dos caminos:

1. **Comando de contribución** (v0.5): genera el reporte sanitizado, muestra una vista previa y requiere confirmación. El destino y el protocolo se definen en un ADR antes de implementarlo.
2. **Pull request:** quien quiera aportar código o datos abre un PR que pasa la CI y se revisa según `CONTRIBUTING.md`.

No se usan issues como canal de datos.

## 10. Calidad

Todo cambio debe pasar:

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo deny check`
- `cargo audit`

Cada chequeo de diagnóstico requiere tests para tres casos: sano, roto y no determinable. Cada módulo de detección requiere al menos un fixture real o sintético y un snapshot.

## 11. Licencia

- Código: `MIT OR Apache-2.0`.
- Datos de la base de conocimiento: `CC BY 4.0`.
- Las contribuciones se aceptan bajo las mismas licencias del área que tocan.

## 12. Roadmap

| Versión | Entrega | Criterio de cierre |
| --- | --- | --- |
| Fase 0 | Repo, SPEC, AGENTS, workspace vacío, CI | Un binario `asux --version` compila y pasa CI en Ubuntu; la CI en Arch se agrega en una tarea posterior |
| v0.1 | `asux scan` | Fixtures de al menos tres equipos; salida correcta con datos faltantes |
| v0.2 | `asux diagnose` | Cada chequeo con tests sano, roto y desconocido |
| v0.3 | `asux report` | Tests de sanitización con valores canario en verde |
| v0.4 | Base de conocimiento y `asux compat` | CI valida esquemas; un modelo desconocido muestra información útil |
| v0.5 | Contribución | Una persona externa aporta su modelo sin ayuda directa |
| v1.0 | Recomendaciones y paquetes | Paquetes AUR, `.deb` y `.rpm`; releases firmados |

## 13. Decisiones abiertas

Cada una se resuelve con un ADR en `docs/adr/` antes de implementarse:

- Ejecución de procesos externos para servicios (5.2).
- Destino y protocolo de `asux submit`.
- Política de firma de releases.
- Criterio para incorporar nuevas familias de laptops.
