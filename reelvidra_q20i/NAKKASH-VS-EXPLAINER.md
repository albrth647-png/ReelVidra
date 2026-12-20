# nakkash vs explainer-video: cambios para igualar y superar a explainer como SaaS

Fecha: 2026-12-20
Alcance: comparación de `nakkash` (motor Rust de `/root/ventas/nakkash`) contra
`explainer-video` (motor Node + Chromium de `/root/ventas/explainer-video`) para
el caso de ReelVidra: video de producto 9:16 con voz, subtítulos, música, SFX,
QA y entrega automática.

Skills de nakkash cargadas: `skills/nakkash/SKILL.md`,
`skills/nakkash-template/SKILL.md`, `skills/nakkash-gradient-bg/SKILL.md`.
También se revisaron `docs/guide/install.md`, `docs/guide/faq.md`,
`docs/design/features.md`, `docs/design/roadmap.md`, `docs/compatibility.md`,
el código de `crates/nakkash-*` y del pipeline `core/product` de explainer.

---

## 1. Resumen ejecutivo

nakkash ya es mejor que explainer en **calidad de render** y en **control de
calidad estático**:

- Render nativo en Rust, composición en coma flotante, motion blur real, 2.5D,
  luces, sombras, 3D, partículas, filtros y códecs propios.
- `check` mide más reglas que `readcheck`: fuera de cuadro, zona segura, judder,
  easing, tiempo de lectura, aglomeración, solapamiento, contraste, flash y pin.
- Sin Chromium: no hay navegador que arrancar ni diferencias de fuentes.
- Sistema de plantillas por `slots`, `brief`, `instance`, `vary` y `batch`.

nakkash pierde hoy como **producto SaaS** porque no tiene la capa de
producción que explainer ya tiene:

| Área | explainer-video | nakkash | Ganador |
|---|---|---|---|
| Render | Canvas 2D en Chromium | Rust nativo, float, motion blur, 3D | nakkash |
| Checks de escena | readcheck (zona segura, solape, contraste, movimiento) | check con 9+ reglas y `fix:` | nakkash |
| Plantillas | 15+ componentes y 2 plantillas de producto | Motor de slots potente, sin plantilla de producto | empate / nakkash si se porta |
| Job de producto | `job.schema.mjs` completo | no existe | explainer |
| Fotos y recorte | descarga, rembg, 7 fondos, composición | imágenes planas, ML opcional para video | explainer |
| Voz | Edge TTS es-MX + alineado por palabra | no tiene TTS | explainer |
| Subtítulos | `captions.json` por palabra + estilos | texto animado por palabra, sin importar SRT | explainer |
| Música y SFX | 6 estilos BGM + 15 SFX sintetizados | capas de audio, sin síntesis ni catálogo | explainer |
| Mezcla | −14 LUFS, ducking, limitador | suma sin limitador ni loudness | explainer |
| MP4 con sonido | directo con ffmpeg | AAC solo en macOS; en Linux no | explainer |
| QA de video final | `qc-video.mjs` (formato, freeze, hook, loudness) | no existe | explainer |
| Preview | servidor local con navegador | frames PNG sueltos | explainer |
| Entrega SaaS | workflow con matrix, Drive, callback | no existe | explainer |
| Binario listo | npm + Chromium (instalación pesada) | compila 6.5 min desde fuente | explainer hoy; nakkash si hay binario publicado |

**Conclusión:** para que nakkash supere a explainer en calidad y velocidad de
producción como SaaS, hay que llevarle al núcleo lo que hoy está en scripts de
explainer (voz, subtítulos, assets, mezcla, QC) y convertirlo en comandos +
plantillas + flujo fail-closed. Con eso, nakkash gana también en velocidad:
sin Chromium, sin Node, sin Python para audio, y con binario precompilado.

---

## 2. Prueba real del pipeline (run 50627742210)

Tiempos medidos en GitHub Actions el 2026-12-20 (job `156219383167`):

| Paso | Tiempo | Resultado |
|---|---:|---|
| Checkout + toolchain Rust + cache | 14 s | ok |
| **Build nakkash-cli** | **393 s** | ok |
| Instalar Python deps (pillow, numpy, scipy, edge-tts, rembg) | 17 s | ok |
| Asegurar ffmpeg | 13 s | ok |
| **Prepare photos and cutouts (rembg)** | **113 s** | ok |
| Componer escenas de producto (7 fondos) | 27 s | ok |
| Voz Edge TTS + captions alineados | 1 s | ok |
| SFX + mezcla −14 LUFS | 5 s | ok |
| Build nakkash scene | 1 s | ok |
| `codecs fetch` (OpenH264 Linux) | 0 s | ok |
| `nakkash check` | 0 s | **error, exit 2** |
| Render H.264 | 0 s | no inició |
| **Total del job** | **593 s (9 min 53 s)** | fallo |

Hallazgos concretos:

1. `nakkash check` funcionó y dio un mensaje claro:
   `comps.detail.layers[card].shapes[0].position[0]: invalid type: string "506"; expected a number`.
   El bug es de `build_scene.py` (escribió `"506"` en vez de `506`), no de nakkash.
2. El workflow tenía `set +e` en el paso de check y siguió al render. Hay que
   hacerlo fail-closed (si `check` falla, no se renderiza y se marca el job como
   fallido).
3. El render H.264 en Linux **sí está disponible** vía OpenH264 descargado por
   `nakkash codecs fetch`; la documentación (`docs/guide/install.md`) está
   desactualizada y dice que H.264 en Linux está planificado.
4. El mayor costo de tiempo no es el render: es **compilar Rust (393 s)** y
   **rembg (113 s)**. Ahí está la mayor ganancia de velocidad para SaaS.

---

## 3. Cambios que necesita nakkash (núcleo Rust)

Prioridad: **P0** = bloquea paridad con explainer; **P1** = necesario para
superar en calidad/velocidad; **P2** = mejora competitiva.
Esfuerzo relativo: S (chico), M (medio), L (grande).

### 3.1 Audio y MP4 con sonido — P0, esfuerzo M

| Qué | Estado en explainer | Estado en nakkash |
|---|---|---|
| MP4 con audio en Linux | ffmpeg + AAC 192 kbps | solo macOS (AudioToolbox). En Linux, `sound.rs` rechaza MP4 con sonido. |
| Loudness | `mix_master.py` normaliza a −14 LUFS | `nakkash-engine/src/mix.rs`: suma sin limitador ni normalización |
| Ducking | música baja bajo la voz | no existe |
| Fade de música | sí | sí (`volume` por keys) |
| SRT/VTT | sí | no |

Cambios:

1. **AAC nativo en Linux/Windows** (o ruta oficial de mux):
   - Opción A (recomendada): integrar un encoder AAC con licencia compatible
     (p. ej. `fdk-aac` tiene licencia no permisiva; evaluar `aac-encoder`
     Apache-2.0/MIT o encoder propio) y escribirlo en `nakkash-encode`.
   - Opción B: añadir `--audio WAV --audio-codec aac` que llame a ffmpeg solo
     para el mux final, con error claro si no está instalado.
   - Mientras tanto: actualizar `render` para que `--out video.mp4` con audio
     funcione de forma transparente y no pida cambiar a `.mov`.
   - Criterio: `nakkash render scene.json --out video.mp4` con capa `audio`
     produce MP4 H.264 + AAC 192k 48 kHz estéreo, `faststart`, en Linux.
2. **Medición de loudness y normalización**:
   - Medir LUFS integrado (ITU-R BS.1770-4) y true peak.
   - Opciones `--lufs -14` y `--true-peak -1` en `render` y en `check`.
   - Limitador con lookahead y techo; aplicar solo al bus final.
   - Automatizar ducking: `duck` por id de capa de voz (envolvente desde el
     audio de voz, ataque 50 ms, release 300 ms, profundidad configurable).
   - Criterio: salida entre −15 y −13 LUFS, true peak ≤ −1 dBTP, sin clipping;
     música al menos 12 dB bajo la voz mientras habla.
3. **Informe de audio** en `check --json`: loudness, pico, voz que excede la
   duración del video (error), silencios > 1 s, capa de voz ausente cuando hay
   capas de audio.

### 3.2 Voz (TTS) y subtítulos — P0, esfuerzo M

explainer tiene `core/audio/tts_align.py`: Edge TTS con voz `es-MX-DaliaNeural`,
rate `+8%`, pitch `+2Hz`, salida WAV + SRT + JSON con tiempos por palabra, y
fail-closed si la voz dura más que el job.

nakkash no tiene TTS ni importación de SRT/captions. Solo tiene texto animado por
palabra/carácter.

Cambios:

1. **Comando `nakkash voice`**:
   - Entrada: `--script`, `--voice es-MX-DaliaNeural`, `--lang es`, `--rate +8%`,
     `--pitch +2Hz`.
   - Salida: WAV 48 kHz estéreo (o mono), `captions.json` con tiempos por
     palabra, `captions.srt`.
   - Implementación recomendada en Rust (websocket Edge TTS + alineado), con
     caché por hash de (texto, voz, rate, pitch, lang).
   - Alternativa inmediata: envolver un script Python, pero rompe el objetivo de
     un solo binario y suma ~1 s de arranque más dependencias (edge-tts, numpy,
     Pillow).
   - Criterio: mismo texto del job Q20i produce duración y palabras equivalentes
     a explainer (±50 ms por palabra), sin Python en el runner.
2. **Subtítulos como capa nativa (`captions`)**:
   - `nakkash captions --srt work/captions.srt --style base` añade al JSON de
     escena un `comp` de subtítulos por palabra con resaltado (`accent`),
     fondo redondeado `rgba(3,5,10,0.84)`, máximo 2 líneas, caja segura,
     palabra activa en `#22D3EE`.
   - Reutilizar las reglas de `check` (text_hold, overlap, unsafe, contrast) sin
     marcar `intended` en las captions.
   - Criterio: las captions se generan desde SRT/captions.json y el check las
     valida; el texto coincide palabra por palabra con el audio.
3. **Validaciones de guion**:
   - `check`: error si la voz dura más que el video (+0.05 s), si una caption
     queda fuera de la línea de tiempo o si hay palabras sin tiempo asignado.
   - Advertencia si supera 20 caracteres por segundo (ya existe `text_hold` en
     estático; falta contra el audio real).
4. **Catálogo de voces**: presets es-MX (Dalia, Jorge) y parámetros por dialecto;
   `--list-voices` con caché.

### 3.3 Assets de producto: descarga, recorte y fondos — P0, esfuerzo M/L

explainer tiene:
- `prepare-assets.mjs`: valida URLs `https://` o rutas relativas, descarga,
  recorta con rembg (opcional), aplica sombra, y si falla el recorte usa modo
  marco (fallback).
- Catálogo de 7 fondos (`core/media/backgrounds/manifest.json`): estudio neutro,
  cálido, frío, oscuro, cocina, sala, exterior; con pared, superficie, horizonte,
  luz, viñeta y grano.
- `compose_scene.py`: compone el cutout sobre el fondo y genera las 5 imágenes de
  escena (`hero`, `zoom`, `lifestyle`, `detail`, `cta`).

nakkash tiene:
- Capas de imagen y video, máscaras, mattes, `corner-pin`, `puppet`, `ml` con
  segmentación ONNX (detrás de la feature `ml`, no compilada por defecto).
- No tiene recorte de fotos fijas, ni catálogo de fondos, ni descarga segura de
  assets, ni composición de producto.

Cambios:

1. **`nakkash assets prepare`**:
   - Validar y descargar imágenes (solo HTTPS, tamaño máximo, MIME real, hashes).
   - Normalizar EXIF, convertir a PNG/WebP con alfa, limitar dimensiones.
   - Cache por hash.
   - Rechazar rutas con `..`, esquemas raros y archivos corruptos con error
     legible.
2. **Recorte de foto fija**:
   - Modelo ONNX fijado por hash (U2Net/ISNet o similar) en `nakkash ml models
     fetch`, ejecutado en un paso de bake aparte (respetar D080: nunca en render).
   - `--cutout auto` con fallback a modo marco y aviso claro.
   - Sombra de contacto opcional y máscara suavizada.
   - Criterio: una foto de producto sobre fondo claro/oscuro da un PNG con alfa
     limpio, con borde suave, sin restos de fondo; si falla, el video sigue con
     modo marco.
3. **Catálogo de fondos de estudio**:
   - Portar los 7 fondos a escenas nakkash (gradientes, luz, viñeta, grano) o
     generarlos como PNG.
   - `background: auto | studio-neutral | ...` en la plantilla de producto.
   - Escena `studio` reutilizable con slots de color y luz.
4. **Composición de escena de producto**:
   - Generar `hero`, `zoom`, `lifestyle`, `detail`, `cta` como capas de una
     misma escena (mejor que precomponer 5 PNG como explainer), con cámara y
     lupa nativas.
   - Ventaja: nakkash puede animar el cutout directamente, sin rasterizar antes.

### 3.4 Plantilla de producto ReelVidra y contrato de job — P0, esfuerzo M

explainer tiene:
- `job.schema.mjs` con: `video_id`, `product.title`, `benefits` (1–3), `cta`,
  `price`, `compareAt`, `hook`, `rating`, `reviews`, `brand`, `featureTitle`,
  `featureDetail`, `logo`, `photos` (1–8), `script` (≤2000), `duration` (15–60),
  `template`, `palette`, `voice`, `lang`, `fps` (24/30/60), `size`, `music`,
  `platform`, `aspect`, `events`, `captions`, `sceneStyle`, `background`.
- Plantillas: `product-hero` (clásica) y `product-scenes` (5 escenas), más 3D
  opcional con ManimGX.
- 4 formatos: 9:16, 4:5, 1:1, 16:9; caja segura por red (TikTok, Facebook,
  YouTube).

nakkash tiene un sistema de plantillas más potente (`slots`, `brief`,
`instance`, `vary`, `batch`) pero sin plantilla de producto ni esquema de job ni
cajas seguras por red.

Cambios:

1. **Plantilla maestra `product-scenes.json`** con slots:
   - textos: título, marca, beneficios 1–3, precio, descuento, rating, reseñas,
     CTA, subtítulos;
   - medios: foto principal, foto detalle, logo, fondo;
   - colores: fondo, acento, tarjeta, texto;
   - opciones: estilo de caption, estilo de CTA, zoom de detalle, duración.
   - Usar `nakkash brief` para que un agente o el Worker llene la plantilla sin
     leer el JSON completo.
2. **Cronómetro guiado por voz**: `nakkash voice` mide la duración real y
   reparte los 5 beats (hero, zoom, lifestyle, detail, cta) con una duración
   mínima y máxima por beat. Si la voz no cabe, error claro (fail closed).
3. **Cajas seguras por red y formato**:
   - Presets `tiktok`, `facebook`, `youtube` × `9:16`, `4:5`, `1:1`, `16:9`.
   - `check` usa la caja del preset, no solo la zona segura general del 5 %.
   - `nakkash render --format` o variantes por slots.
4. **Componentes de producto como plantillas/recetas nakkash** (P1):
   captions con resaltado, tarjeta CTA con botón, estrellas de rating, precio y
   precio tachado, tarjeta de beneficio, lupa de detalle, badge loop, before/after,
   price tag, logo reveal, transiciones (dip a negro 0.2 s), bloom.
   - Preferir JSON con slots sobre código; así `vary` y `batch` funcionan gratis.
5. **Validador de job** (P0):
   - `nakkash product validate --job job.json` (o wrapper en ReelVidra) con el
     mismo contrato que explainer, rechazando claves desconocidas.
   - Criterio: un job de explainer válido se acepta tal cual y produce una
     escena nakkash equivalente.

### 3.5 QA de video final y fail-closed — P0, esfuerzo S/M

explainer tiene `readcheck` (estático, antes de render) y `qc-video.mjs`
(después de render): formato, dimensiones, fps, duración, movimiento en los
primeros 2 s (hook), sin tramos negros o congelados > 1.2 s, pista de audio y
loudness entre −16 y −12 LUFS. Si algo falla, el video no se entrega.

nakkash tiene un `check` estático mejor que `readcheck`, pero no revisa el MP4
final.

Cambios:

1. **`nakkash qc <video.mp4> [--scene scene.json] --json`**:
   - Decodificar el MP4 y verificar: contenedor, códec, perfil, dimensiones,
     fps, duración real vs esperada (±1 frame), faststart, pista de audio,
     loudness y pico.
   - Métricas de imagen: frames negros, congelados (diferencia entre frames),
     movimiento en el primer 2 s, cambios de escena.
   - Salida JSON con `passed`, `issues[]`, `metrics{}` y exit code ≠ 0 si falla.
2. **Auto-QC en `render`** (opcional `--qc`): ejecutar QC al terminar y fallar
   el comando si no pasa; no dejar MP4 "listo" si falla.
3. **Códigos de error máquina-legibles** en todos los comandos
   (`kind`, `code`, `message`, `fix`) para que el Worker decida callback
   `failed` sin leer texto libre.
4. **`check --strict`**: avisos (`W`) también fallan. Explicar en el reporte la
   diferencia y usar `--strict` en producción.
5. Criterio: un MP4 sin audio, con 1.5 s congelado, con 10 s de negro o a
   −20 LUFS falla el QC con un mensaje que dice exactamente qué corregir.

### 3.6 Preview y revisión rápida — P1, esfuerzo M

explainer tiene servidor local con Chromium y preview de componentes. nakkash
solo tiene `render --frame` (PNG por frame).

Cambios:

1. **`nakkash preview scene.json --port 8787`**: servidor HTTP local que renderiza
   frames bajo demanda y los muestra en el navegador con línea de tiempo, play y
   scrub. Sin Chromium del lado del render; el navegador del usuario solo ve
   imágenes.
2. **Contact sheet**: `nakkash frames scene.json --sheet 6 --out frames` que
   arma una sola imagen con 6–12 frames (inicio, cada beat, final).
3. **`--watch`** en preview o render de frames para re-renderizar al guardar.
4. **Poster y preview del video**:
   - `--poster frame.png` y `--poster-webp` (frame 0 o frame elegido).
   - `--preview-gif` o WebP animado corto para la UI de ReelVidra.
   - Criterio: el SaaS puede mostrar miniatura y preview antes de gastar el
     render completo.

### 3.7 Distribución y velocidad de producción — P0 para SaaS, esfuerzo M

Hoy compilar nakkash cuesta **393 s por ejecución** en GitHub Actions (con
caché). El render en sí no es el cuello de botella.

Cambios:

1. **Binarios precompilados** en GitHub Releases para Linux x86_64, macOS y
   Windows (cuando esté), con checksum SHA-256 y versión.
   - El workflow de ReelVidra descarga el binario (5–10 s) en vez de compilar.
   - Alternativa temporal: cachear `target/release/nakkash` por hash de
     `Cargo.lock` + commit de nakkash.
2. **`nakkash codecs fetch` y `nakkash ml models fetch`** con hash fijado y
   caché de Actions; error temprano si falta el códec o el modelo.
3. **`--threads N` y presupuesto de memoria** en `render` y `batch`, para correr
   varios jobs en un runner sin competir por CPU/memoria.
4. **Render más rápido que tiempo real** como meta medible:
   - Meta: video 20 s 1080×1920 30 fps en ≤ 20 s con 2 vCPU (sin contar voz ni
     assets).
   - `nakkash batch` hoy renderiza variantes una por una; documentar y permitir
     paralelismo por proceso/matrix.
5. **Caché de voz, assets, fondos y fuente** por hash: repetir un job no vuelve
   a descargar ni a recortar.
6. **Versionado**: `nakkash --version --json` con versión del binario, formato de
   escena y códec H.264; el pipeline falla si la versión no es la fijada.

### 3.8 Documentación y pruebas — P1, esfuerzo S/M

1. Actualizar `docs/guide/install.md`: H.264 en Linux vía OpenH264 ya existe;
   describir `codecs fetch`, límites de AAC y mux.
2. Actualizar `docs/design/features.md` y `docs/design/roadmap.md`: ya existen
   3D con luces/esferas, partículas, `ml`, GPU opcional; el estado descrito está
   atrasado.
3. Documento de errores y códigos de salida de `check` (0 ok, 2 error de esquema,
   etc.) y cuándo usar `--strict`.
4. Pruebas:
   - Escena de referencia ReelVidra (Q20i) renderizada en CI con frames dorados
     (0, 45, 128, 160, 260, 340, 420, 500, 580).
   - Pruebas de `voice` (duración y tiempos por palabra), `captions` (conteo de
     palabras y estilos), `mix` (LUFS y pico), `qc` (fallos plantados), `assets`
     (URL inválida, imagen corrupta, sin alfa).
   - Prueba de regresión: mismo job → mismo hash de frames.

---

## 4. Cambios en la capa ReelVidra (no en el núcleo nakkash)

Estos no cambian el motor, pero son necesarios para que el SaaS use nakkash:

1. **Driver `build-product` con nakkash**:
   `job.json` → validar → assets (cutout + fondos) → voz + captions → mezcla →
   `build_scene.py`/plantilla → `check --strict` → render → mux → QC → poster →
   Drive → callback.
2. **Fail-closed en el workflow**: el paso de `check` debe cortar el job si falla
   (hoy usa `set +e` y sigue). Revisar también `build_scene.py` (el error del run
   `position` como texto `"506"`).
3. **Workflow con matrix** para hasta 10–20 jobs, caché de binario, códecs,
   modelos rembg/ONNX y fuentes; artefactos `video.mp4`, poster y preview; subida
   a Drive y callback `done`/`failed` con `WORKER_TOKEN`.
4. **Tokens y secretos** fuera de logs y commits; el token del remoto no debe
   imprimirse.
5. **Chunks para videos largos**: si un job supera 60 s o el límite de tiempo del
   runner, partir en segmentos y unir como hace explainer (`stitch.mjs`), o
   renderizar en un solo paso si el render es más rápido que tiempo real.
6. **Plantilla de job** equivalente a `job.schema.mjs` y ejemplos 15 s / 20 s /
   30 s.

---

## 5. Cómo nakkash supera a explainer (metas medibles)

| Meta | explainer hoy | Meta nakkash |
|---|---|---|
| Dependencias del render | Node 22 + Chromium + Playwright + ffmpeg + Python | 1 binario + ffmpeg (o ninguno si AAC nativo) |
| Tiempo de escena/check | segundos con navegador | < 1 s |
| Render 20 s 1080×1920 | tiempo real o más (Canvas + captura) | ≤ 20 s con 2 vCPU |
| Peso del MP4 | ~3–8 MB | ≤ 9.3 Mbps (`web`), con techo configurable |
| Audio | −14 LUFS, AAC 192k | −14 ± 1 LUFS, true peak ≤ −1 dBTP, ducking |
| QA | readcheck + QC | `check --strict` + `qc` sobre el MP4, con JSON |
| Determinismo | depende de Chromium/fuentes | mismo hash de frames en misma CPU, fuentes fijadas |
| Plantillas | 2 de producto | plantilla maestra con slots + `batch`/`vary` |
| Calidad visual | Canvas 2D, sin motion blur real | float, motion blur, 3D, luces, 10-bit/ProRes cuando aplique |

Métricas de aceptación del piloto Q20i:

- Mismos 20 s, 1080×1920, 30 fps, misma voz y mismos tiempos de escena.
- `check --strict` sin errores ni avisos.
- `qc` pasa: H.264 + AAC, loudness −14 ± 1 LUFS, sin freeze > 1.2 s, hook con
  movimiento.
- Comparación de frames con explainer: SSIM ≥ 0.95 por frame en las 9 muestras,
  o diferencia visual justificada por motion blur/3D.
- Tiempo total del pipeline tibio (binario cacheado, assets cacheados) ≤ 60 s.

---

## 6. Orden de trabajo recomendado

1. **Arreglar el pipeline actual** (P0, inmediato): `position` numérico en
   `build_scene.py`, `check` fail-closed, render + mux + frames. Confirmar que el
   Q20i sale con nakkash.
2. **Audio y MP4**: AAC/ mux + loudness + limitador + ducking. Sin esto no hay
   video de producto entregable en Linux.
3. **Voz y captions**: `nakkash voice` + `nakkash captions` o wrapper; quitar
   Python del camino crítico.
4. **Assets**: `assets prepare`, recorte ONNX con fallback, catálogo de fondos y
   composición de escena de producto.
5. **Plantilla de producto + job schema + safe boxes** y validación.
6. **QC de video + códigos de error + fail-closed**.
7. **Binario precompilado + cache de Actions** para bajar de ~10 min a < 1 min
   tibio.
8. **Preview, contact sheet, poster/preview, docs y pruebas doradas**.
9. **Workflow SaaS**: matrix, Drive, callback, chunks.

---

## 7. Evidencia y referencias

- Run fallido: `https://github.com/albrth647-png/ReelVidra/actions/runs/50627742210`
  (job `156219383167`).
- Log clave: `error: comps.detail.layers[card].shapes[0].position[0]: invalid type: string "506"; expected a number`.
- Código de audio nakkash: `crates/nakkash-encode/src/sound.rs` (AAC solo
  macOS), `crates/nakkash-engine/src/mix.rs` (suma sin limitador).
- `nakkash check`: `crates/nakkash-cli/src/commands/check.rs`; reglas en
  `skills/nakkash/SKILL.md`.
- Docs desactualizadas: `docs/guide/install.md` (H.264 Linux), `docs/design/features.md`.
- Pipeline explainer: `core/product/build-product.mjs`, `job.schema.mjs`,
  `prepare-assets.mjs`, `compose.mjs`, `scene-composer.mjs`,
  `core/render/readcheck.mjs`, `core/render/qc-video.mjs`,
  `core/audio/tts_align.py`, `core/audio/mix_master.py`,
  `core/audio/synth_audio.py`, `core/media/backgrounds/manifest.json`,
  `.github/workflows/render.yml`.
- Escena y workflow actuales: `reelvidra_q20i/build_scene.py`,
  `reelvidra_q20i/job.json`, `.github/workflows/render-reelvidra-video.yml`.
