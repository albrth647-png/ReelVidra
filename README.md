# nakkash

**An open-source, AI-native engine for programmable motion graphics and video.**

Describe a video as a small scene file. nakkash checks it, edits it and renders it, with no browser and nothing else to install.

![A scene file, the render command, and the video nakkash made from it](docs/media/demo.gif)

- **Scenes are data.** A few lines say what should happen; nakkash works out every frame.
- **Made for agents.** One-line edits, checks that answer in numbers, and no frames to look at.
- **Native rendering.** Float-precision compositing, true motion blur, H.264/HEVC/ProRes/AV1 straight out.
- **Existing work comes in.** `.aep` projects and `.mogrt` templates import as scenes ([compatibility](docs/compatibility.md)).

**Status:** early development; build from source or download the precompiled Linux binary (`v0.1.0` in GitHub Releases). The project was called motion until 2026-11-17 ([why nakkash](docs/design/decisions/D073-the-project-is-named-nakkash.md)).

## Showcase

Every frame below is rendered by nakkash from a scene file in this repository.

| | | |
|:---:|:---:|:---:|
| [![Product launch](docs/media/showcase/product-launch.gif)](examples/showcase/product-launch.json) | [![Brand system](docs/media/showcase/brand-system.gif)](examples/showcase/brand-system.json) | [![Data story](docs/media/showcase/data-story.gif)](examples/showcase/data-story.json) |
| Product launch | Brand system | Data story |
| [![Kinetic type](docs/media/examples/kinetic-type.gif)](examples/advanced/kinetic-type.json) | [![Shapes](docs/media/examples/shape-mark.gif)](examples/advanced/shape-mark.json) | [![Camera and depth](docs/media/examples/camera-depth.gif)](examples/advanced/camera-depth.json) |
| Kinetic type | Shapes | Camera and depth |

More: [showcase](examples/showcase/README.md) · [advanced examples](examples/advanced/README.md) · [examples](examples/README.md)

## ReelVidra product video pipeline

nakkash is the render engine behind ReelVidra, a SaaS that makes product videos for TikTok Shop, Facebook and YouTube. This repository also holds the product job, the render workflow and the template catalog:

- [Product video templates](docs/temples/README.md): 10 templates for the SaaS panel, the seller flow (choose template, fill slots, generate) and one guide per niche: [skincare](docs/temples/skincare.md), [cocina](docs/temples/cocina.md), [hogar](docs/temples/hogar.md), [gadgets](docs/temples/gadgets.md), [moda](docs/temples/moda.md) and [herramientas](docs/temples/herramientas.md).
- [Q20i job](reelvidra_q20i/README.md): product job, scene builder and manual workflow.
- [render-reelvidra-video.yml](.github/workflows/render-reelvidra-video.yml): `voice`, `codec` and `assets` jobs in parallel, then `render` (needs all three). Artifact: `out/video.mp4`.
- No explainer-video in the render path: voice with `edge-tts`, scene images with `build_scene.py` + Pillow, captions and audio natively in nakkash.

## Try it

```
cargo run -q -p nakkash-cli -- render examples/launch.json --out /tmp/launch.mp4
```

The first build compiles the workspace once. Then open the scene, change a word or a colour, and render again.

## Documentation

- [Getting started](docs/guide/getting-started.md): why nakkash, use cases, every command.
- [Scene format](docs/design/scene-format.md): every key a scene can hold.
- [For agents](docs/guide/for-agents.md): install the agent skills with `nakkash skill install` (scenes, templates, and [gradient backgrounds](skills/nakkash-gradient-bg/SKILL.md)), then the loop an agent follows.
- [Writing a video from scratch](docs/guide/from-scratch.md): the guide for agents.
- [Filling a template](docs/guide/fill-a-template.md): how an agent makes a variant of a template from its brief and an instance.
- [Product video templates](docs/temples/README.md): 10 templates and niche guides for the ReelVidra SaaS.
- [Compatibility](docs/compatibility.md): `.aep`, `.mogrt`, vector footage, what is planned.
- [All documentation](docs/README.md) · [Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

Rust developers, motion designers and people who work in desktop compositing tools are all welcome: see [Contributing](CONTRIBUTING.md).

## Licence

Apache-2.0 or MIT, at your option. See [LICENSE-APACHE](LICENSE-APACHE) and [LICENSE-MIT](LICENSE-MIT).
