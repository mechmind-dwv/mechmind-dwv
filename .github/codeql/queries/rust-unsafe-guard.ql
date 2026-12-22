/**
 * @name Código unsafe detectado
 * @description Detecta bloques unsafe en Rust para revisarlos a mano.
 *              Es la consulta "rust-unsafe-guard" del MechMind Security
 *              Protocol, conservada y construida a partir del borrador
 *              original.
 *
 *              ESTADO: construida pero NO activa. El workflow
 *              .github/workflows/codeql.yml analiza hoy python y
 *              javascript-typescript; el soporte de CodeQL para Rust es
 *              reciente y limitado. Esta consulta se activará cuando se
 *              añada "rust" a la matriz de lenguajes y se publique el pack
 *              de consultas (ver .github/codeql/README.md). La sintaxis
 *              sigue la librería rust de CodeQL y puede necesitar ajuste
 *              contra la versión del pack vigente en ese momento.
 * @kind problem
 * @problem.severity warning
 * @precision high
 * @id mechmind/rust-unsafe-guard
 * @tags security
 *       mechmind
 */

import rust

from UnsafeBlock ub
select ub, "¡Código unsafe detectado! Revisa que los invariantes se cumplen."
