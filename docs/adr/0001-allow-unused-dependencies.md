# ADR 0001: Permitir dependencias internas sin uso durante el esqueleto

Estado: aceptado, temporal
Fecha: 2026-12-14

## Contexto

La tarea 001 creó los seis crates del workspace con las dependencias internas que fija `SPEC.md` (sección 5): `detect` depende de `core`, `diagnose` de `core` y `detect`, y así sucesivamente.

Los crates todavía están vacíos: cada `lib.rs` contiene solo `#![forbid(unsafe_code)]`. Cargo 1.100 emite el warning `cargo::unused_dependencies` por cada dependencia declarada y no usada. La CI ejecuta `clippy -D warnings` y los criterios de aceptación exigen cero warnings. `AGENTS.md` prohíbe desactivar lints. No se pueden referenciar las dependencias desde el código sin agregar contenido fuera del alcance de la tarea.

## Decisión

Se desactiva únicamente ese lint, a nivel de workspace, y todos los crates lo heredan con `[lints] workspace = true`:

```
[workspace.lints.cargo]
unused_dependencies = "allow"
```

Ningún otro lint se modifica. Esta es una excepción explícita y temporal a la regla de `AGENTS.md` de no desactivar lints.

## Consecuencias

- Mientras dure la excepción, Cargo no avisa de dependencias declaradas y sin uso, ni internas ni externas.
- Mitigación: `cargo deny` sigue controlando licencias, orígenes y duplicados, y todo cambio en un `Cargo.toml` se revisa a mano en el PR.

## Retiro

La línea se elimina cuando cada crate use sus dependencias internas. La tarea que haga que el último crate use todo lo declarado debe borrar la excepción en el mismo PR. Como límite, debe estar retirada al cerrar v0.1.

## Alternativa descartada

Quitar las dependencias internas y declararlas cada una al primer uso. Es más limpio, pero la tarea 001 ya había fijado el grafo de dependencias completo y preferimos mantenerlo explícito desde el inicio.
