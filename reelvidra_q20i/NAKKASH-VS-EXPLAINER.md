# nakkash vs explainer-video: cambios para superar a explainer como SaaS

Versión: 2 · 2026-12-20
Alcance: comparación de `nakkash` (motor Rust, `/root/ventas/nakkash`) contra
`explainer-video` (Node + Chromium, `/root/ventas/explainer-video`) para el caso
ReelVidra: video de producto 9:16 con voz, subtítulos, música, SFX, QA y
entrega automática.
Esta versión re-verifica cada afirmación de la v1 contra el código real y
contra fuentes de internet de diciembre de 2026.

## Principio: se conserva la arquitectura de nakkash

Este documento no propone copiar la arquitectura de explainer-video (Node,
Chromium, Python). Lo que explainer hace se lleva a la forma propia de nakkash:

- Un solo binario Rust y sus crates; sin Node, sin Chromium, sin Python y sin
  ffmpeg en el render.
- La escena sigue siendo el JSON de nakkash (`comps`, `layers`, `anim`,
  `check`); las plantillas siguen siendo `slots`, `brief`, `instance`, `vary`
  y `batch`.
- Cada pieza nueva es un comando o una opción de nakkash (`voice`, `captions`,
  `assets prepare`, `qc`), con tests y registro de decisión (D<numero>), no un
  script externo.
- El bake (recorte ONNX, voz, assets) sigue separado del render (D080): el
  render no descarga archivos ni ejecuta redes neuronales.
- Se reutilizan los crates y capacidades que nakkash ya tiene: `nakkash-onnx`
  con `ort`, `nakkash-audio`, `nakkash-ml`, `nakkash-encode`.

De explainer se toma el contrato de producto y las metas de calidad (qué
campos tiene un job, qué caja segura usa TikTok, qué loudness pide el
mercado), no su código.

## 0. Resumen de la verificación (v1 → v2)

| Afirmación v1 | Evidencia | Veredicto |
|---|---|---|
| AAC solo en macOS en nakkash | `crates/nakkash-encode/src/sound.rs`: `#[cfg(target_os = "macos")] const AAC_BITRATE`; `encode_sound` rechaza MP4 con sonido si no hay AAC del sistema | **Confirmado** |
| Mezcla sin limitador ni loudness | `crates/nakkash-engine/src/mix.rs`: "Layers are summed with no limiter." | **Confirmado** |
| `check` tiene `--strict` | No existe. `check.rs` solo acepta `path` y `--baseline`. Sale 1 con errores, 0 con avisos, 2 con error de esquema | **Corregido**: `--strict` y `--json` hay que crearlos |
| Falta `--threads` | Ya existe: `limit_threads` en `nakkash-engine` y flag global `--threads N` en la CLI (`main.rs`) | **Corregido**: ya está; falta `--memory` |
| `nakkash frames --sheet` para contact sheet | `frames` es replay/hashes de muestras grabadas (D94), no extrae PNG de una escena. Para un PNG se usa `render --frame N` | **Corregido**: contact sheet es comando nuevo |
| AAC con crate `aac-encoder` | En 2026 existe `rusty_aac` (AAC-LC puro en Rust, sin FFI, 3–8× más rápido que el AAC de FFmpeg), `syom` y `oxideav-aac` | **Actualizado** |
| Loudness y limitador en Rust | Crates `ebur128` (port de libebur128), `ebur128-stream` (BS.1770-4 puro, true peak) y `levelize` (limitador lookahead con 4× oversampling) | **Actualizado** |
| Voz: Edge TTS es la opción | Edge TTS es un servicio no oficial de Microsoft; en octubre de 2026 cambió la validación de token (edge-tts ≤7.2.x da 403; se necesita 7.3.1+). Recomendación de la industria: no basar un SaaS comercial en él | **Nuevo riesgo**: usar TTS local como primario y Edge TTS como respaldo |
| Recorte con "U2Net/ISNet o similar" | ISNet general (Apache-2.0) es el mejor equilibrio en CPU (~1.7 s/foto); BiRefNet en CPU es pesado (35 s y 12 GB con el export antiguo; 6.5 s y 1.6 GiB con re-export DeformConv); u2net es rápido pero falla bordes | **Actualizado**: ISNet por defecto, BiRefNet opcional |
| H.264 en Linux planificado (docs) | Funciona vía OpenH264 con `nakkash codecs fetch` (binario Cisco BSD + licencia de patentes AVC sin coste); D184; `docs/guide/install.md` está desactualizado | **Confirmado**, y docs hay que corregir |
| Caja segura segura para TikTok: x 72–940, y 140–1440 | `explainer-video/core/runtime/formats.js` usa ese preset, pero la medición pública de 2026 del In-Feed de TikTok da 120 px a los lados, 240 arriba y 660 abajo en 1080×1920. Las captions del Q20i en y=1348 quedan por debajo de 1260 | **Nuevo riesgo real**: mover captions y cajas por plataforma |
| nakkash gana en calidad de render | `docs/design/quality.md`: linear-light float, dithering, motion blur real, sub-pixel, 5 capas de calidad (gates, fidelity, craft lint, requirements, votos humanos), reglas de `check` con defectos plantados | **Confirmado y ampliado** |
| nakkash pierde en capa de producto | Confirmado en código: no hay TTS, captions, SRT, loudness, cutout de foto fija, fondos, job schema, QC de MP4 ni binario publicado (`publish = false`, nada en crates.io) | **Confirmado** |

Conclusión: la v1 acertó en el diagnóstico. La v2 corrige tres datos (flags
que ya existen, `--strict` que no existe, cajas TikTok desactualizadas), añade
dos riesgos nuevos (Edge TTS no oficial en 2026 y captions bajo la UI de
TikTok) y elige opciones técnicas verificadas para cada pieza.

---

## 1. Cómo se verificó

Skills cargadas en esta sesión: `hyperframes`, `3d-product-video`,
`ui-ux-pro-max`. Skills propias de nakkash leídas del repo:
`skills/nakkash/SKILL.md`, `skills/nakkash-template/SKILL.md`,
`skills/nakkash-gradient-bg/SKILL.md`.

Código nakkash leído: `crates/nakkash-cli/src/commands/{check,check,codecs,frames,render,mod}.rs`,
`crates/nakkash-cli/src/main.rs`, `crates/nakkash-encode/src/{sound,h264}.rs`,
`crates/nakkash-engine/src/mix.rs`, `crates/nakkash-ml/Cargo.toml`,
`crates/nakkash-onnx/Cargo.toml`, `Cargo.toml`, `docs/design/{quality,roadmap}.md`,
`docs/guide/install.md`.

Código explainer leído: `core/product/job.schema.mjs`,
`core/render/{qc-video,readcheck}.mjs`, `core/audio/{mix_master,tts_align}.py`,
`core/media/{backgrounds/manifest.json,cutout_photo.py}`,
`core/runtime/formats.js`, `package.json`.

Internet (diciembre de 2026): crates.io (`rusty_aac`, `ebur128`, `levelize`,
`oxideav-aac`), GitHub (`ebur128-stream`), `ort.pyke.io`, benchmarks de
rembg/BiRefNet/ISNet, estado de Edge TTS, `openh264.org/faq.html`,
`tech.ebu.ch/docs/r/r128.pdf` y medición de zona segura de TikTok.

---

## 2. Comparativa actualizada

| Nivel de producción | explainer-video | nakkash hoy | Gap / meta |
|---|---|---|---|
| Render visual | Canvas 2D en Chromium, captura por frame | Rust, float linear-light, dither, motion blur real, 2.5D/3D, luces, partículas, filtros, GPU opcional | nakkash ya gana; falta plantilla de producto y recetas |
| Check de escena | `readcheck` en navegador (zona segura, solape, contraste, movimiento) | `check` sin render: 10 reglas (offscreen, unsafe, judder, easing, text_hold, crowd, overlap, contrast, flash, pin), defectos plantados, baseline, `fix:` | nakkash gana; añadir `--strict` y `--json` |
| Voz | Edge TTS es-MX + tiempos por palabra | `nakkash voice` (Edge TTS, tiempos por palabra) | P0: cubierto (local opcional fuera de v1) |
| Subtítulos | `captions.json` por palabra, estilos | sin SRT/captions nativas | P0: capa `captions` desde SRT/JSON |
| Música y SFX | 6 BGM + 15 SFX sintetizados en Python | capas de audio con gain/fade, sin síntesis | P1: catálogo + síntesis nativa |
| Mezcla | −14 LUFS, ducking −9 dB, limitador | suma sin limitador; sin loudness | P0: EBU R128 + limitador + ducking |
| MP4 con sonido | ffmpeg (H.264 + AAC) | AAC solo macOS; Linux rechaza MP4 con sonido | P0: AAC puro en Rust (`rusty_aac`) |
| Assets | descarga, rembg, 7 fondos, composición | imágenes planas; ML ONNX detrás de feature | P0: `assets prepare` + ISNet + fondos |
| Contrato de job | `job.schema.mjs` completo, 2 plantillas, 4 formatos | motor de slots/brief/vary/batch sin plantilla producto | P0: plantilla maestro + `validate` |
| Zonas seguras | cajas por plataforma en `formats.js` | solo `unsafe` 5 % general | P0: cajas por plataforma y formato |
| QC de video final | `qc-video.mjs` (códec, fps, freeze, negro, hook, LUFS) | no existe | P0: `nakkash qc` + `render --qc` |
| Preview | servidor con navegador | `render --frame` PNG sueltos | P1: preview HTTP + contact sheet + poster |
| Binario | npm + Chromium + Playwright + ffmpeg + Python | compila 393 s en CI; `publish = false` | P0: binario precompilado + caché |
| Velocidad de render | tiempo real o peor | nativo, multihilo (`--threads`), pero sin meta medida | P0: medir presupuesto y meta |
| Entrega SaaS | workflow con matrix, Drive, callback | sin workflow de entrega | Capa ReelVidra |

Regla de separación: **núcleo nakkash** = lo que un motor de video debe
tener (audio, voz, captions, assets, QC, plantillas, velocidad). **Capa
ReelVidra** = job, workflow, Drive, callback, créditos.

---

## 3. Cambios en el núcleo nakkash (priorizados)

Prioridad: **P0** bloquea entregar videos de producto en Linux; **P1** hace
que nakkash supere a explainer en calidad y velocidad; **P2** ventaja
competitiva.
Esfuerzo: S (≤1 día), M (2–4 días), L (1–2 semanas).

### 3.1 Audio y MP4 con sonido — P0, M

Estado verificado:
- `sound.rs`: AAC-LC solo con encoder del sistema en macOS. En Linux, MP4 con
  sonido da error y sugiere `.mov` o `.wav`.
- `mix.rs`: suma de capas sin limitador, sin medición de loudness, sin ducking.

Avance (2026-12-20): ya están hechos el AAC-LC en Rust puro (D228), el
loudness EBU R128 con limitador (`--lufs`, `--true-peak`, D229), el ducking
nativo (`--duck voice`, D230) y el informe de audio en `check` (D231).
Hecho también: el workflow de ReelVidra usa la capa de audio nativa y
`--lufs -14 --true-peak -1` (sin mux ffmpeg) y las captions suben a y=1168
(fuera de la UI de TikTok). Captions nativas (D232): `nakkash captions` desde
SRT/JSON, medidas en las fuentes propias del motor. `check` gana `--strict`
(avisos también fallan) y `--json` (salida máquina-legible). `build_scene.py`
deja de generar captions en Python y el workflow las añade con `nakkash captions`.
El paso de check del workflow es fail-closed (`set -euo pipefail` + `--strict`).
Pendiente: sustituir `mix_master.py` por capas de voz, música y SFX separadas
con `--duck voice` y síntesis nativa (P1), y verificar el render completo
del Q20i con el flujo nuevo (run disparado, sin esperar resultado).
Avance voz (2026-12-20): `nakkash voice` con proveedor `edge` (subprocess a
edge-tts, con `--boundary WordBoundary` para tiempos por palabra), caché por
hash, salida WAV + captions JSON/SRT (un cue por palabra), fail-closed por
duración. El proveedor local Supertonic se retiró: Edge TTS ya da tiempos por
palabra sin modelo extra. QC de contenedor: `nakkash qc` (códec, dims, fps,
duración, audio, loudness, faststart).

Cambios:
1. **AAC-LC en Rust puro** (`rusty_aac` v2.3.x, o `syom`/`oxideav-aac` como
   alternativas) dentro de `nakkash-encode`. Sin FFI, sin ffmpeg, sin depender
   del sistema. Escribir el track en MP4 con `faststart` (moov al inicio).
   Criterio: `nakkash render scene.json --out video.mp4` con capa de audio
   genera H.264 + AAC-LC 192 kbps 48 kHz estéreo en Linux, macOS y Windows.
   Licencia: revisar y fijar en `deny.toml` antes de integrar.
2. **Loudness EBU R128 nativo** con `ebur128` o `ebur128-stream`: LUFS
   integrado, rango de loudness y true peak con 4× oversampling.
   Opciones `--lufs -14`, `--true-peak -1` en `render` y medición en `check`.
3. **Limitador lookahead** en el bus final (estilo `levelize`: 4× oversampling,
   techo configurable, release corto). Nunca limitar pistas individuales.
4. **Ducking automático**: `"duck": {"by": "voice", "depth": -9, "attack": 0.05, "release": 0.3}`
   en capa de música; envolvente derivada de la voz.
5. **Informe de audio** en `check`: voz más larga que el video (error),
   silencios > 1 s (aviso), capa de voz ausente, picos antes del limitador.
6. Criterio: salida −14 ± 1 LUFS, true peak ≤ −1 dBTP, sin clipping; música
   ≥ 12 dB bajo la voz mientras habla.

### 3.2 Voz (TTS) con proveedor intercambiable — P0, M

Hallazgo de internet: Edge TTS es un servicio interno de Microsoft sin SLA;
en octubre de 2026 cambió la validación de token y las versiones viejas de
`edge-tts` dejaron de funcionar (403). Sirve hoy con `edge-tts >= 7.3.1`, pero
no es base para un SaaS comercial.

Diseño recomendado:
1. **`nakkash voice`** con proveedor Edge TTS (primario y único en v1):
   - Subprocess a `edge-tts` con `--boundary WordBoundary`, reintentos, timeout y
     fallo cerrado. Sin dependencia de un modelo local.
   - Proveedor elegido por job: `"voice": {"provider": "edge", "voice": "es-MX-..."}`.
   - Un proveedor local (Supertonic/Piper/Kokoro) queda fuera de v1; se añade
     solo si Edge TTS deja de funcionar.
2. **Tiempos por palabra**: los modelos locales dan timestamps por token/fonema;
   si un proveedor no los da, alinear con VAD/forced alignment. Salida WAV
   48 kHz + `captions.json` (palabras) + `captions.srt`.
3. **Caché por hash** de (texto, voz, rate, pitch, lang, proveedor).
4. **Fail-closed**: si la voz dura más que el video o no hay tiempos, error
   con código máquina-legible.
5. Criterio: mismo guion del Q20i produce duración y palabras dentro de ±50 ms
   respecto a explainer, sin Python en el runner, y el pipeline no depende de
   un servicio de Microsoft para entregar.

### 3.3 Subtítulos nativos — P0, S/M

- `nakkash captions --srt work/captions.srt --style base` añade un `comp` de
  captions por palabra con resaltado de la palabra activa (`accent`), caja
  `rgba(3,5,10,0.84)`, máximo 2 líneas, dentro de la caja segura de la
  plataforma.
- Reutilizar las reglas de `check` (`text_hold`, `overlap`, `unsafe`,
  `contrast`) sin `intended`, para que las captions sí se validen.
- **Zona segura TikTok**: la medición pública de 2026 del In-Feed 1080×1920 es
  120 px a los lados, 240 arriba y **660 abajo** (área segura 840×1020). El
  preset actual de explainer (72/140/140/**480**) deja las captions del Q20i en
  y=1348, dentro de la franja que tapa la UI (y > 1260). Cambiar la caja de
  captions a y ≤ 1240 para TikTok o hacerla configurable por plataforma.
- Validación: error si una caption sale de la línea de tiempo, si hay palabras
  sin tiempo o si la velocidad supera 20 caracteres por segundo.
- Criterio: captions generadas desde SRT/JSON, validadas por `check`, con texto
  idéntico al audio.

### 3.4 Assets: descarga, recorte y fondos — P0, M/L

- **`nakkash assets prepare`**: solo HTTPS o ruta relativa, tamaño máximo, MIME
  real, hash, sin `..`, rechazo de corruptos con error legible, caché por hash.
- **Recorte ONNX** reutilizando `nakkash-onnx` (`ort` 2.0 `load-dynamic`) y el
  sistema de modelos fijados por hash de `nakkash-ml` (`ml models fetch`):
  - Modelo por defecto: **ISNet general (Apache-2.0)**, ~1.7 s/foto en CPU con
    la mejor precisión/velocidad de los benchmarks 2026.
  - Opcional calidad alta: **BiRefNet General (MIT)** subido como re-export con
    `DeformConv` nativo (6.5 s y 1.6 GiB en 4 vCPU; el export antiguo tarda
    35 s y 12 GB — no usar).
  - `u2net` como modo rápido.
  - `--cutout auto` con fallback a modo marco y aviso claro.
  - Respetar D080: el recorte es un bake, nunca dentro de `render`.
- **Catálogo de 7 fondos** (`core/media/backgrounds/manifest.json`: estudio
  neutro, cálido, frío, oscuro, cocina, sala, exterior) portado a escenas
  nakkash o PNG con slots de color y luz.
- **Composición de producto**: `hero`, `zoom`, `lifestyle`, `detail`, `cta`
  como capas nativas de una misma escena (cámara, lupa y grano nativos), no
  como 5 PNG precompuestos. Así se anima el cutout con motion blur real.
- Criterio: foto de producto sobre fondo claro/oscuro da PNG con alfa limpio;
  si falla el recorte, el video sigue con modo marco.

### 3.5 Plantilla maestra de producto y contrato de job — P0, M

1. `templates/product-scenes` con slots de texto (título, marca, beneficios
   1–3, precio, precio tachado, rating, reseñas, CTA, captions), medios (foto,
   detalle, logo, fondo), colores (fondo, acento, tarjeta, texto), opciones
   (estilo de caption, CTA, zoom, duración), y `brief`/`instance`/`vary`/`batch`
   para llenarla.
2. **Cronómetro guiado por voz**: la duración real de la voz reparte los 5
   beats (hero, zoom, lifestyle, detail, cta) con mínimos y máximos; si no cabe,
   error.
3. **Cajas seguras por plataforma × formato** (TikTok, Facebook, YouTube × 9:16,
   4:5, 1:1, 16:9). En `check` usan la caja del preset, no solo el 5 % general.
   Valores TikTok 9:16 recomendados: laterales 120, arriba 240, abajo 660
   (conservador frente al preset de explainer 72/140/140/480).
4. **Validador**: `nakkash product validate --job job.json`, el mismo contrato
   que `job.schema.mjs`, rechazando claves desconocidas.
5. **Recetas de componentes** (P1): CTA con botón, estrellas, precio tachado,
   tarjeta de beneficio, lupa, badge, before/after, logo reveal, transiciones.
   Preferir JSON con slots sobre código para que `vary`/`batch` funcionen.
6. Criterio: un job de explainer válido se acepta tal cual y produce una escena
   nakkash equivalente.

### 3.6 QA de video final y fail-closed — P0, S/M

Estado (2026-12-20): `check --json` y `check --strict` hechos. `nakkash qc`
hecho para contenedor, códec, dims, fps, duración, audio, loudness y faststart.
QC por frames (negros, congelados, hook, cambios de escena) añadido a
`nakkash qc`. Pendiente: `render --qc`.
`nakkash product validate` añadido.
`nakkash sheet` y `nakkash preview` añadidos.
Workflow `release-nakkash.yml` añadido (binario precompilado).
Golden frames: carpeta y doc (3.9).
`render --qc` añadido.
Plantilla maestra completa (3.5): beats, voice sync, components, beats command.

Cambios:
1. `check --json` (salida máquina-legible con `errors[]` y `warnings[]`) y
   `check --strict` (los `W` también fallan; obligatorio en producción).
2. **`nakkash qc <video.mp4> [--scene scene.json] --json`**: contenedor, códec,
   perfil, dimensiones, fps, duración real vs esperada (±1 frame), `faststart`,
   pista de audio, loudness y true peak; frames negros, congelados (>1.2 s),
   movimiento en los primeros 2 s (hook), cambios de escena. Exit ≠ 0 si falla.
3. `render --qc`: ejecuta QC al terminar y no deja MP4 "listo" si falla.
4. **Códigos de error máquina-legibles** (`kind`, `code`, `message`, `fix`) en
   todos los comandos, para que el Worker decida `failed` sin leer texto libre.
5. Criterio: un MP4 sin audio, con 1.5 s congelado, con 10 s de negro o a
   −20 LUFS falla el QC diciendo exactamente qué corregir.

### 3.7 Velocidad y distribución — P0 para SaaS, M

Presupuesto real del run 50627742210 (593 s):

| Paso | Tiempo | Cuello | Acción |
|---|---:|---|---|
| Build nakkash-cli | 393 s | compilación Rust | binario precompilado por release + checksum, o caché de `target` por hash de `Cargo.lock` + commit |
| rembg / cutout | 113 s | modelo + Python | ISNet en `nakkash-onnx` + caché por hash de foto |
| Componer escenas (7 fondos) | 27 s | Python PIL | composición nativa en nakkash |
| ffmpeg install + mux | 15 s | dependencia externa | AAC nativo en nakkash, sin ffmpeg |
| Python deps | 17 s | dependencia externa | binario único |
| TTS + mezcla + check + build | 7 s | ok | mantener |

Cambios:
1. **Binarios precompilados** en GitHub Releases (Linux x86_64, macOS) con
   SHA-256 y versión; hoy no hay crates publicados (`publish = false`). Cachear
   también `target/release/nakkash` por hash de `Cargo.lock` mientras tanto.
2. `codecs fetch` y `ml models fetch` con hash fijado y caché de Actions.
3. `--threads N` ya existe; falta `--memory` (existe `limit_memory` en engine,
   sin flag) y documentar `batch` en paralelo por proceso.
4. **Meta de render**: 20 s 1080×1920 30 fps en ≤ 20 s con 2 vCPU (medir en CI
   con `bench`).
5. **Caché por hash** de voz, assets, fondos y fuentes.
6. `nakkash --version --json` con versión del binario, formato de escena y
   códecs; el pipeline falla si no coincide con la versión fijada.
7. Criterio: pipeline tibio (binario y assets cacheados) ≤ 60 s por video.

### 3.8 Preview, poster y revisión — P1, M

- `nakkash preview scene.json --port 8787`: servidor local que dibuja frames
  bajo demanda (el navegador del usuario muestra imágenes, no hay Chromium en
  el render).
- Contact sheet: comando nuevo (no `frames`, que ya es replay de muestras):
  `nakkash sheet scene.json --frames 9 --out frames/sheet.png`.
- `--watch` para re-renderizar frame al guardar.
- `--poster frame.png` y mini preview WebP/GIF para la UI del SaaS.

### 3.9 Documentación y pruebas — P1, S/M

1. `docs/guide/install.md`: H.264 en Linux existe vía OpenH264
   (`nakkash codecs fetch`, binario Cisco BSD + licencia AVC sin coste); AAC
   solo macOS hoy; describir `codecs fetch`.
2. `docs/design/features.md` y `roadmap.md`: actualizar estado (3D, luces,
   partículas, `ml`, D184).
3. Documento de errores y códigos de salida de `check` (0, 1, 2) y `--strict`.
4. Pruebas: escena Q20i con frames dorados (0, 45, 128, 160, 260, 340, 420,
   500, 580); pruebas de `voice`, `captions`, `mix` (LUFS/pico), `qc` (fallos
   plantados) y `assets` (URL inválida, corrupta, sin alfa); regresión: mismo
   job → mismo hash de frames.

---

## 4. Cambios en la capa ReelVidra (no en el núcleo)

1. **Arreglar primero** (pendiente, del run fallido):
   - `reelvidra_q20i/build_scene.py`: `"position": [fmt_num(...), fmt_num(...)]`
     en `card`, `card_w/card_h` y `stars` escribe strings; debe ser número.
   - `.github/workflows/render-reelvidra-video.yml`: el paso de `check` usa
     `set +e`; debe ser fail-closed (`set -euo pipefail`, extraer status y
     cortar).
   - Captions en y=1348: mover a y ≤ 1240 para TikTok (ver 3.3).
2. Driver `build-product` con nakkash: `job.json` → validar → assets →
   voz/captions → mezcla → plantilla/escena → `check --strict` → render → QC →
   poster → Drive → callback.
3. Workflow con matrix (hasta 10–20 jobs), caché de binario/códecs/modelos,
   artefactos `video.mp4`, poster y preview; Drive + callback `done`/`failed`
   con `WORKER_TOKEN`.
4. Tokens y secretos fuera de logs y commits; nunca imprimir el token del remoto.
5. Chunks para videos largos (>60 s o límite del runner): partir y unir, o
   renderizar en un paso si el render es más rápido que tiempo real.
6. Plantilla de job equivalente a `job.schema.mjs` y ejemplos 15/20/30 s.

---

## 5. Metas medibles (nakkash supera a explainer)

| Meta | explainer hoy | Meta nakkash |
|---|---|---|
| Dependencias del render | Node 22 + Chromium + Playwright + ffmpeg + Python | 1 binario (sin Node, sin Chromium, sin Python, sin ffmpeg) |
| Tiempo de escena/check | segundos con navegador | < 1 s |
| Render 20 s 1080×1920 | tiempo real o peor | ≤ 20 s con 2 vCPU |
| Peso del MP4 | 3–8 MB | ≤ 9.3 Mbps (`web`), techo configurable |
| Audio | −14 LUFS, AAC 192k | −14 ± 1 LUFS, true peak ≤ −1 dBTP, ducking −9 dB |
| Voz | Edge TTS (no oficial) | Edge TTS con fail-closed y tiempos por palabra |
| QA | readcheck + QC | `check --strict --json` + `qc` sobre el MP4 |
| Determinismo | depende de Chromium/fuentes | mismo hash de frames en misma CPU |
| Plantillas | 2 de producto | plantilla maestra con slots + `batch`/`vary` |
| Calidad visual | Canvas 2D | float linear-light, motion blur real, dither, 3D, luces |
| Pipeline tibio | min | ≤ 60 s por video |

Aceptación del piloto Q20i: mismos 20 s, 1080×1920, 30 fps, misma voz y
tiempos; `check --strict` sin errores ni avisos; `qc` pasa; captions fuera de
la UI de TikTok; comparación de frames con explainer (SSIM ≥ 0.95 en las 9
muestras o diferencia justificada por motion blur/3D); pipeline tibio ≤ 60 s.

---

## 6. Orden de trabajo recomendado

1. **P0 inmediato**: arreglar `build_scene.py`, `check` fail-closed y captions
   en zona segura; confirmar que el Q20i sale con nakkash.
2. **Audio**: AAC en Rust puro + EBU R128 + limitador + ducking (3.1).
3. **Voz y captions**: `nakkash voice` con proveedor local + respaldo, y capa
   `captions` nativa (3.2, 3.3).
4. **Assets**: `assets prepare`, recorte ISNet con `nakkash-onnx`, fallback,
   fondos y composición nativa (3.4).
5. **Plantilla de producto + validación + cajas seguras** (3.5).
6. **QC de video + `check --strict --json` + códigos de error** (3.6).
7. **Binario precompilado + caché** para bajar de ~10 min a < 1 min tibio (3.7).
8. **Preview, sheet, poster, docs y pruebas doradas** (3.8, 3.9).
9. **Workflow SaaS**: matrix, Drive, callback, chunks (sección 4).

---

## 7. Evidencia y fuentes

Código:
- Run fallido: `https://github.com/albrth647-png/ReelVidra/actions/runs/50627742210`
  (job `156219383167`); log: `comps.detail.layers[card].shapes[0].position[0]:
  invalid type: string "506"; expected a number`.
- `crates/nakkash-encode/src/sound.rs`, `crates/nakkash-encode/src/h264.rs`,
  `crates/nakkash-engine/src/mix.rs`, `crates/nakkash-cli/src/commands/{check,mod,codecs,frames}.rs`,
  `crates/nakkash-cli/src/main.rs`, `crates/nakkash-onnx/Cargo.toml`,
  `crates/nakkash-ml/Cargo.toml`.
- `docs/design/quality.md`, `docs/design/roadmap.md`, `docs/guide/install.md`,
  `skills/nakkash/SKILL.md`.
- explainer: `core/product/job.schema.mjs`, `core/render/qc-video.mjs`,
  `core/render/readcheck.mjs`, `core/audio/{tts_align,mix_master}.py`,
  `core/media/{cutout_photo.py,backgrounds/manifest.json}`,
  `core/runtime/formats.js`.

Internet (consultado 2026-12-20):
- AAC en Rust: `https://crates.io/crates/rusty_aac`, `https://crates.io/crates/oxideav-aac`,
  `https://docs.rs/syom/latest/syom`.
- Loudness y limitador: `https://crates.io/crates/ebur128`,
  `https://github.com/vanjamodrinjak21/ebur128-stream`, `https://crates.io/crates/levelize`,
  `https://tech.ebu.ch/docs/r/r128.pdf`.
- ONNX en Rust: `https://ort.pyke.io/`.
- Recorte de fondo: `https://www.creativeainews.com/articles/rembg-background-removal-models-tested-2026`,
  `https://www.rakibulinux.com/blogs/self-host-background-removal-api-rembg`,
  `https://www.cutoutlabs.com/blog/birefnet-cpu-inference-without-losing-quality`,
  `https://huggingface.co/withoutbg/withoutbg-openweights-onnx`.
- TTS: `https://freeapihub.com/blog/best-free-text-to-speech-apis`,
  `https://www.ma-no.org/en/software/mastering-local-text-to-speech-models-the-best-choices-in-2026`,
  `https://quick-tts.com/text-to-speech/spanish/`.
- OpenH264: `http://www.openh264.org/faq.html`.
- Zona segura TikTok: `https://www.manypixels.co/blog/social-media-design/tiktok-ad-specs`.
