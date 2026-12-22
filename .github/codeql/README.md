# 🛡️ MechMind Security Protocol

Configuración avanzada de CodeQL de este repositorio, construida en su sitio:
fuera de `.github/workflows/`, que es solo para workflows. La intención
original vivía en `.github/workflows/codeql-codeql-config.yaml`, donde GitHub
la leía como un workflow inválido (faltaban `jobs`, sobraban las claves de
configuración). Aquí no se pierde nada de aquel trabajo: se construye bien.

## Qué hace cada fichero

- **`mechmind-config.yml`** — la configuración del análisis, con el esquema
  válido de CodeQL:
  - Nombre: *MechMind Security Protocol*.
  - Consultas por defecto activas (`disable-default-queries: false`) más la
    suite `security-extended`.
  - Alcance concentrado en `projects/mechbot-2x/src` y `docs/ai-research`,
    ignorando `**/tests/**` y `**/experimental/**`. Ojo: `paths` limita el
    análisis a esas rutas; para ampliarlo a todo el repo, retira esa clave.
- **`queries/python-injection-check.ql`** — consulta personalizada que marca
  llamadas a `input()` para revisar su sanitización.
- **`queries/rust-unsafe-guard.ql`** — consulta personalizada que marca
  bloques `unsafe` de Rust. Construida pero aún no activa: el workflow no
  analiza Rust todavía (soporte de CodeQL reciente y limitado); se activará
  al añadir `rust` a la matriz de lenguajes.

Las consultas personalizadas están construidas y conservadas, pero todavía
no referenciadas desde la configuración: activarlas exige publicarlas como
query pack resoluble, y hacerlo a ciegas podría invalidar la ejecución. Es
el siguiente paso de construcción, no un descarte.

## Pasos manuales que quedan (desde el móvil)

El default setup de CodeQL ya está desactivado, así que el análisis avanzado
ya puede subir sus resultados SARIF. Quedan dos toques en
`.github/workflows/codeql.yml` y la carpeta `workflows/`, que Muse no puede
empujar (permiso de workflows):

1. **Activar esta configuración**: en el paso *Initialize CodeQL* de
   `codeql.yml`, añade la línea `config-file` dentro de `with:`:

   ```yaml
       - name: Initialize CodeQL
         uses: github/codeql-action/init@v3
         with:
           languages: ${{ matrix.language }}
           config-file: ./.github/codeql/mechmind-config.yml
   ```

2. **Mover los ficheros mal ubicados**: una vez fusionado el PR que crea esta
   carpeta, retira de `.github/workflows/` los ficheros
   `codeql-codeql-config.yaml` y `codeql-custom-queries.qls`. No se pierde
   trabajo: su contenido ya vive construido aquí, en `.github/codeql/`, con
   el esquema correcto y las consultas como consultas reales. Es un traslado
   de casa, no un borrado de la idea.
