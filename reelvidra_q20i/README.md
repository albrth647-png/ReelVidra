# Video Soundcore Q20i con el motor nakkash

Esta carpeta reproduce el video de producto Q20i (20 s, 1080×1920, 30 fps) con el motor nakkash, sin explainer-video. Todo el trabajo pesado corre en GitHub Actions (`.github/workflows/render-reelvidra-video.yml`).

## Piezas

- `job.json`: producto, textos, voz, música y SFX del job, con `aspect` y `resolution` (por defecto `9:16` y `1080p`).
- `build_scene.py`: genera `build/scene.json` para nakkash. Usa las imágenes de `work/scenes/` y el audio de `work/mix.wav`, y escribe las composiciones `hero`, `zoom`, `lifestyle`, `detail` y `cta`, las transiciones y los textos. Escala a cualquier tamaño con `--size WxH` o con `aspect` + `resolution` del job.
- `build_template.py`: arma la escena de una de las 10 plantillas (`../templates/<slug>.json`) a partir de una instancia con `slots`.
- `verify_layouts.py`: script de CI que construye la escena Q20i en los 16 tamaños y cada plantilla en las 4 proporciones, pasa `nakkash check --strict` y renderiza un frame de muestra por proporción y plantilla.
- `../.github/workflows/render-reelvidra-video.yml`: workflow manual (`workflow_dispatch`) con 4 jobs; input `size` con los 16 tamaños (`auto` usa el del job).
- `../.github/workflows/render-proportions-check.yml`: workflow manual que ejecuta `verify_layouts.py`.

## Flujo en Actions

1. `voice` (paralelo): descarga el binario precompilado `nakkash` v0.1.0, instala `edge-tts` y genera `work/voice.wav` y `work/captions.srt` con `es-MX-DaliaNeural`.
2. `codec` (paralelo): descarga el binario y ejecuta `nakkash codecs fetch` (H.264).
3. `assets` (paralelo): con Pillow, descarga la foto hero y genera `work/scenes/scene-{hero,zoom,lifestyle,detail}.png`.
4. `render` (espera a los 3 jobs): descarga los artefactos, copia `voice.wav` a `mix.wav`, ejecuta `build_scene.py --platform <input>` (tiktok, facebook o youtube; default `tiktok`) con el tamaño elegido, añade captions con `nakkash captions --cues work/captions.srt --platform <input> --max-cps 22`, valida con `nakkash check --strict` y renderiza con `nakkash render --codec h264 --video-quality web --lufs=-14`.
5. Artefacto: solo `out/video.mp4`.

## Proporciones y resoluciones

- 9:16: 720x1280, 1080x1920, 1440x2560, 2160x3840 (4K).
- 4:5: 720x900, 1080x1350, 1440x1800, 2160x2700.
- 1:1: 720x720, 1080x1080, 1440x1440, 2160x2160.
- 16:9: 1280x720, 1920x1080, 2560x1440, 3840x2160.

Cada proporción usa su caja segura (ver `SAFE_FRACTIONS` en `build_scene.py`) y el layout se coloca por fracciones de esa caja.

## Uso local

```bash
python3 reelvidra_q20i/build_scene.py --work work --out build/scene.json --job reelvidra_q20i/job.json --platform tiktok --size 1080x1920 --nakkash-root "$PWD"
```

Necesita `work/captions.srt` (en el paso de captions), `work/scenes/*.png` y, si existe, `work/mix.wav`. El servidor local no instala Pillow ni nakkash: las pruebas de layout corren en Actions (`render-proportions-check.yml`).
