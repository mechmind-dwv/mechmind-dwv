# Historia de `.github/` — MechMind

Esta carpeta conserva, con su contenido íntegro, las piezas de la etapa de
aprendizaje de MechMind que vivían dentro de `.github/` sin que GitHub las
ejecutara o reconociera. No se borra trabajo: se traslada a su casa, con su
historia contada, para que `.github/` quede solo con lo vivo.

Inventario completo (22-12-2026): 55 ficheros en `.github/`, de los que 13
estaban en su sitio. El resto eran duplicados, borradores y fragmentos de
prompts guardados como ficheros.

## Qué hay aquí

### `workflows-dormidos/`
Tres workflows reales que GitHub nunca ejecutó: vivían en una carpeta llamada
`workflows ` —con un espacio al final— y en subcarpetas.

- `deploy-mechbot.yml`: despliegue de MechBot-2X por `scp` a un robot
  placeholder. Se reactivará cuando exista robot destino real.
- `profile-update.yml`: actualización de perfil con
  `anuraghazra/github-readme-stats@latest`, que no es una GitHub Action.
  Su función la cubren hoy `main.yml` y `github-stats.yml`.
- `security-check.yml`: auditoría con `actions-rs/audit-check` (archivado).
  Su función la cubren Cargo Audit, Quality Gate y CodeQL.

### `dependabot/`
- `dependabot-2025.yaml`: el primer Dependabot del proyecto (mayo de 2025),
  con YAML inválido y un ecosistema `ros2` inexistente. Su intención —vigilar
  Rust, Python, Actions y ROS2— vive hoy construida en
  `.github/dependabot.yml`, con seis entradas agrupadas y semanales.
- `ecosystem.yaml`: fragmento suelto de la entrada pip de `docs/ai-research`.

### `fragmentos-stats/`
Fragmentos de prompts y borradores de la época en que se construyeron las
tarjetas de estadísticas del README: el prompt de implementación, el paso
Tech Radar, la lista de temas, dos borradores de workflow de stats y el paso
de commit «sexy» en dos versiones.

### `codeql/` (traslado en PR aparte)
Los borradores anteriores del MechMind Security Protocol: la «CodeQL
Fortress», el OMEGA PROTOCOL, las primeras consultas y fragmentos pegados.
El protocolo vivo es `.github/codeql/mechmind-config.yml`.

### `security/` (traslado en PR aparte)
Las copias de la política de seguridad que vivían en `.github/SECURITY/` y
en la carpeta espejo `.github/.guthub/` (con marcadores de conflicto de
merge de la época Termux). La política oficial y única es `SECURITY.md` en
la raíz, que es la que GitHub reconoce.

## Lo que sigue vivo en `.github/`

`dependabot.yml`, las plantillas de issue y PR, `.github/codeql/` con el
MechMind Security Protocol y sus consultas, y los seis workflows:
`codeql`, `docs`, `github-stats`, `main`, `quality-gate` y `rust-ci`.
