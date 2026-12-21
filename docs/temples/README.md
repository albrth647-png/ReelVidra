Estado: Borrador — 2026-12-21

# Plantillas de video de producto (SaaS)

Esta carpeta reúne las 10 plantillas de video de producto del SaaS y una guía por nicho para el vendedor. El motor sirve para TikTok, Facebook y YouTube, en proporciones 9:16, 4:5, 1:1 y 16:9 (720p a 4K).

## Documentos

- [plantillas.md](plantillas.md): las 10 plantillas completas (concepto, beats, slots, brief, instance, vary, batch, QC) y su implementación (`templates/<slug>.json`, builder, migración 0021, API y panel).
- Guías por nicho:
  - [Skincare y belleza](skincare.md)
  - [Cocina](cocina.md)
  - [Hogar y organización](hogar.md)
  - [Gadgets y electrónica](gadgets.md)
  - [Moda y accesorios](moda.md)
  - [Herramientas y ferretería](herramientas.md)

## Cómo funciona en el SaaS

1. El vendedor elige una plantilla en el panel.
2. Llena los slots del formulario (fotos, textos, precio, color).
3. El sistema valida cada slot contra el brief.
4. El vendedor ve la vista previa y pulsa "Generar video".
5. El SaaS crea la instance, renderiza con el motor y entrega el video.

El vendedor nunca toca la escena.

- **Slots:** campos del formulario.
- **Brief:** validación y ayuda de cada campo.
- **Instance:** registro guardado del producto.
- **Vary:** botón "Crear variante" (cambia uno o más slots y regenera).
- **Batch:** botón "Aplicar a varios productos" (una instance por producto).

## Mapa: plantilla → nichos

| # | Plantilla | Nichos principales | Duración |
|---|-----------|--------------------|----------|
| 1 | Result Flash | skincare, moda, hogar | 8-12s |
| 2 | Challenge Escalation | cocina, gadgets, herramientas | 15-20s |
| 3 | Split Proof | hogar, moda | 20-25s |
| 4 | Mini Story | skincare, hogar, cocina | 20-25s |
| 5 | Price Drop | skincare, hogar, gadgets | 15-18s |
| 6 | La Radiografía | gadgets, cocina, herramientas | 14-18s |
| 7 | El Marcador | gadgets | 14-18s |
| 8 | El Mostrador Giratorio | moda, hogar | 15-20s |
| 9 | La Ecuación | gadgets, cocina | 12-16s |
| 10 | La Báscula | cocina, herramientas, hogar | 15-18s |

## Reglas para todas las plantillas

- Sin persona real: el motor usa fotos + texto + voz + música.
- Fotos mínimas: 720px de ancho; foto principal del producto, 1080px.
- Texto corto: 2-8 palabras por slot de texto.
- Precio real y verificable.
- Mute-first: el video se entiende sin sonido (captions quemados).
- Zonas seguras por plataforma: TikTok, Facebook y YouTube. Cada proporción (9:16, 4:5, 1:1 y 16:9) tiene su propia caja segura en fracciones del lienzo (`SAFE_FRACTIONS` en `reelvidra_q20i/build_scene.py`); el layout usa fracciones de la caja y la tipografía escala con ella.
- Resoluciones y proporciones: 720p, 1080p, 1440p, 2K y 4K; 9:16, 4:5, 1:1 y 16:9. Los tamaños salen de `aspect` + `resolution` o de `--size` (WxH).
- QC mínimo: 5% píxeles no negros, 2 cambios de escena y movimiento en el hook antes de 2s.
