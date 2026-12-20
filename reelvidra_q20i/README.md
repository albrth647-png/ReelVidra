# Video Soundcore Q20i con el motor nakkash

Esta carpeta reproduce el último video de `explainer-video`
(`test_autonomo_v2/job.json`, 20 s, 1080×1920, 30 fps) con el motor de render
nakkash. Todo el trabajo pesado corre en GitHub Actions (`.github/workflows/render-reelvidra-video.yml`).

## Piezas

- `job.json`: copia exacta del job de explainer-video (producto, textos, voz, música y SFX).
- `build_scene.py`: genera `build/scene.json` para nakkash. Copia las imágenes de escena,
  crea el recorte de la lupa, mide textos con la fuente Inter del repo, y escribe las
  composiciones `hero`, `zoom`, `lifestyle`, `detail` y `cta`, las transiciones y las
  captions.
- `../.github/workflows/render-reelvidra-video.yml`: workflow manual (`workflow_dispatch`).

## Flujo en Actions

1. Compila `nakkash-cli` (`cargo build --release --locked -p nakkash-cli`).
2. Clona `my-explainer-video` y corre sus scripts de assets:
   `prepare-assets.mjs` (fotos + cutout rembg), `compose_scene.py` (fondos + producto),
   `tts_align.py` (voz Edge TTS `es-MX-DaliaNeural` + captions) y `mix_master.py`
   (mezcla a -14 LUFS con música `editorial_pulse` y SFX).
3. `build_scene.py` arma la escena nakkash.
4. `nakkash codecs fetch`, `nakkash check`, `nakkash render --codec h264 --video-quality web`.
5. El sonido se pega con `ffmpeg` (`-c:v copy -c:a aac`): nakkash en Linux no tiene
   codificador AAC para MP4, por eso la escena nakkash es solo imagen.
6. Sube como artefacto el MP4, frames de muestra, `scene.json`, `check.txt` y captions.

## Uso local

```bash
python3 reelvidra_q20i/build_scene.py --work work --out build/scene.json
```
