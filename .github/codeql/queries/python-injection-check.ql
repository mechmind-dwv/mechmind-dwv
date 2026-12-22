/**
 * @name Posible inyección de código vía input()
 * @description Detecta llamadas a input() cuyo resultado puede acabar
 *              ejecutándose o interpretándose sin sanitizar. Es la consulta
 *              "python-injection-check" del MechMind Security Protocol,
 *              construida como consulta CodeQL real a partir del borrador
 *              original.
 * @kind problem
 * @problem.severity warning
 * @security-severity 6.0
 * @precision medium
 * @id mechmind/python-injection-check
 * @tags security
 *       mechmind
 */

import python

from CallNode call
where
  call.getFunction().(NameNode).getId() = "input"
select call,
  "¡Posible inyección de código! Llamada a input(): valida y sanitiza el " +
    "valor antes de usarlo en eval/exec, comandos del sistema o consultas."
