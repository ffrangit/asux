# AGENTS.md: reglas para agentes de código

Este archivo es contexto permanente para cualquier agente que escriba código en este repositorio. Léelo completo antes de cada tarea. La especificación completa está en `SPEC.md`; si algo aquí contradice a `SPEC.md`, gana `SPEC.md` y debes avisarlo.

## Roles

- **Arquitectos (humanos):** definen tareas, criterios de aceptación y revisan cada diff. Toman todas las decisiones de diseño.
- **Agente:** implementa exactamente lo que pide la tarea. No decide diseño, no amplía alcance, no refactoriza lo que no se pidió.

## Qué es el proyecto

ASUX es una CLI en Rust que diagnostica la compatibilidad de laptops ASUS (ROG y TUF) con Linux. Es de solo lectura, no requiere root y no usa red. Ver `SPEC.md`.

## Reglas inquebrantables

1. **Sin `unsafe`.** Cada crate lleva `#![forbid(unsafe_code)]`.
2. **Solo lectura.** Ningún código escribe en el sistema fuera de un directorio de salida indicado explícitamente por el usuario.
3. **Sin red.** Ninguna dependencia ni código realiza conexiones de red salvo que una tarea y un ADR lo autoricen.
4. **Sin procesos externos.** No se ejecutan comandos externos salvo los listados en un ADR aprobado.
5. **Toda lectura del sistema pasa por `SystemRoot`.** Nunca uses `std::fs` directamente sobre rutas del sistema.
6. **Sin dependencias nuevas** sin aprobación explícita en la tarea. Si crees que hace falta una, detente y pregunta.
7. **Sin `unwrap()`, `expect()` ni `panic!`** en código de producción. Se permiten en tests.
8. **Datos desconocidos son `unknown`,** nunca un valor por defecto que parezca válido.
9. **Nunca inventes datos de hardware, compatibilidad o fuentes.** Si no tienes evidencia, el dato no existe.
10. **Privacidad:** el reporte se construye con lista blanca de campos. Nunca incluyas serial, UUID, MAC, hostname, usuario, rutas bajo `/home`, IPs ni SSID.

## Flujo de trabajo por tarea

1. Lee la tarea: objetivo, alcance, criterios de aceptación y archivos permitidos.
2. Si algo es ambiguo, pregunta antes de escribir código.
3. Escribe primero los tests que expresan los criterios de aceptación.
4. Implementa lo mínimo para que pasen.
5. Ejecuta los comandos de verificación (abajo) y corrige hasta que todo esté en verde.
6. Entrega un resumen corto: qué cambiaste, qué decisiones tomaste, qué quedó fuera.

Una tarea toca solo los archivos y crates indicados. Si necesitas tocar otros, detente y avisa.

## Comandos de verificación

Antes de dar una tarea por terminada deben pasar todos:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
```

Nunca desactives un lint, un test o un chequeo para que algo pase. Si un chequeo falla por una causa que no entiendes, repórtalo.

## Estilo de código

- Edición 2024, formato por `rustfmt` sin configuración personalizada salvo que `rustfmt.toml` la defina.
- Sin comentarios en línea. Los nombres deben explicar el código; si algo necesita explicación, se refactoriza o va a un ADR.
- Documentación `///` solo en la API pública de los crates de librería.
- Errores tipados con `thiserror` en librerías. `anyhow` solo en `asux-cli`.
- Funciones pequeñas y con una sola responsabilidad. Preferir tipos explícitos (newtypes, enums) a cadenas y booleanos sueltos.
- Los estados se modelan con enums. Un chequeo siempre devuelve `Pass`, `Warn`, `Fail` o `Unknown`, con evidencia.
- Salida determinista: ordena colecciones antes de serializarlas.

## Tests

- Cada módulo de detección: al menos un fixture bajo `fixtures/` y un test de snapshot con `insta`.
- Cada chequeo de diagnóstico: tres tests, caso sano, caso roto y caso no determinable.
- Sanitización: tests con valores canario en los fixtures que fallan si algún identificador llega al reporte.
- Los fixtures nunca contienen datos personales reales. Si provienen de un equipo real, se anonimizan antes de entrar al repositorio.
- Los tests no deben depender del hardware donde corren.

## Estructura del repositorio

```
crates/
  asux-core/
  asux-detect/
  asux-diagnose/
  asux-report/
  asux-knowledge/
  asux-cli/
fixtures/
knowledge/
docs/
  adr/
SPEC.md
AGENTS.md
CONTRIBUTING.md
```

Dirección de dependencias permitida: `core` no depende de nada interno; `detect` → `diagnose` → `report`; `knowledge` depende solo de `core`; `cli` une todo. No se crean ciclos.

## Control de cambios

- Un commit por cambio lógico, con mensaje en formato Conventional Commits (`feat:`, `fix:`, `test:`, `docs:`, `chore:`).
- Una rama por tarea. Nunca se hace push directo a `main`.
- Todo PR pasa la CI completa y se revisa por un humano antes de mergear.
- Toda decisión de diseño no trivial se registra como ADR en `docs/adr/`, con contexto, decisión y consecuencias.

## Cuando dudes

Detente y pregunta. Es mejor una pregunta corta que un diff grande en la dirección equivocada. Nunca rellenes huecos con suposiciones, y nunca amplíes el alcance por tu cuenta.
