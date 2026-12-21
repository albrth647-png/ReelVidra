Estado: Borrador — 2026-12-21

# 10 Plantillas Nuevas y Únicas para el Motor ReelVidra (nakkash)

Índice general y mapa por nicho: [README.md](README.md).

Basadas en investigación de formatos virales TikTok Shop 2026 (UGCLive: 43 videos, 11 formatos; Nolyn: 24 videos virales dic 2026; Playhead: 19 videos con 3.8-39.2M views).

Cada plantilla es parte del SaaS: el vendedor elige una plantilla en el panel, llena los slots con los datos de su producto y el sistema genera el video. El sistema de slots escalable (plantilla → brief → instance → vary → batch) es compatible con el motor nakkash (escenas PNG + texto + voz + música, sin persona real).

Aunque la investigación viene de TikTok Shop, estas plantillas sirven para TikTok, Facebook y YouTube. El vendedor elige la plataforma y el motor usa su zona segura. Las resoluciones van de 720p a 4K y los márgenes escalan con la resolución.

| Plataforma | Formato | Margen seguro (1080x1920) |
|------------|---------|---------------------------|
| TikTok | 9:16 | laterales 120 px, arriba 240 px, abajo 660 px |
| Facebook | 9:16 | laterales 65 px, arriba 269 px, abajo 672 px |
| YouTube | 9:16 | izquierda 100 px, derecha 200 px, arriba 250 px, abajo 300 px |

Las demás proporciones tienen su propia caja segura en fracciones del lienzo (`SAFE_FRACTIONS` de `reelvidra_q20i/build_scene.py`):

| Proporción | TikTok (izq/der · arriba/abajo) | Facebook (izq/der · arriba/abajo) | YouTube (izq/der · arriba/abajo) |
|------------|----------------------------------|-------------------------------------|----------------------------------|
| 9:16 | 11.1% / 11.1% · 12.5% / 34.4% | 6.0% / 6.0% · 14.0% / 35.0% | 9.3% / 18.5% · 13.0% / 15.6% |
| 4:5 | 6.0% / 6.0% · 6.0% / 13.0% | 5.5% / 5.5% · 7.0% / 13.0% | 5.5% / 7.5% · 6.0% / 9.0% |
| 1:1 | 6.0% / 6.0% · 6.0% / 11.0% | 5.5% / 5.5% · 7.0% / 11.0% | 5.5% / 7.0% · 6.0% / 8.0% |
| 16:9 | 7.5% / 7.5% · 8.0% / 14.0% | 6.0% / 6.0% · 8.0% / 13.0% | 6.0% / 6.0% · 6.0% / 10.0% |

Cada plantilla define el tamaño con `--size` (ancho x alto) o con `aspect` + `resolution` en la instancia/job (`9:16`, `4:5`, `1:1`, `16:9` × `720p`, `1080p`, `1440p`, `4K`).

## Parte 1: plantillas 1 a 5

## Patrones clave de los videos virales (de la investigación)

- Abrir mid-escena (no posed product)
- Probar el producto en ~5 segundos
- Usar un número específico
- Que parezca contenido orgánico (mute-first)
- Captions quemados
- Resultado visible en el primer frame
- Hooks que más venden: demostración (9/19), producto solo (3/19), pattern interrupt (3/19)
- Duración ideal: 6-15s (result first), 14-25s (satisfying demo), 20-35s (price guess), 35-50s (old way vs new way)
- Price/deal hooks venden 1.53x más por view; unboxing 1.37x; demo 0.92x

---

## Plantilla 1: "El Resultado en 3 Segundos" (Result Flash)

**Concepto:** El resultado es el primer frame. Un número. Un gesto. Loop. Ultra corto. El viewer ve el "after" antes de saber qué producto es.

**Inspiración:** Result First (UGCLive, 58M views lip mask, 49M views jeans) + "me the second" meme (21M views). Adaptado para motion graphics sin persona real.

**Duración:** 8-12s (loop natural para el feed)

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Resultado | 0-2s | Foto del resultado (close-up) | "2 semanas in" | Fade in + Ken Burns push |
| 2. Zoom detalle | 2-4s | Zoom al detalle clave | beneficio principal | Zoom in elástico |
| 3. Beneficio | 4-6s | Foto del producto | "1 gesto. 0 esfuerzo." | Pills animadas stagger |
| 4. Precio punch | 6-8s | Precio grande | "$12.99" | Scale 0.6→1.0 elástico + flash |
| 5. CTA | 8-10s | Botón | "Pide el tuyo" | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `resultado_foto` | image | image | Foto close-up del resultado (piel, ropa puesta, superficie limpia) |
| `detalle_foto` | image | image | Foto del detalle clave del producto |
| `producto_foto` | image | image | Foto del producto solo |
| `numero` | text | title | Número con tiempo ("2 semanas in", "day 14") |
| `beneficio` | text | body | Beneficio principal en 1 línea |
| `precio` | text | price | Precio con símbolo |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento (punch, flash) |
| `background` | color | background | Color de fondo |

**Brief (qué necesita cada slot):**
- `resultado_foto`: close-up del resultado, fondo limpio, min 1080px, aspect 9:16
- `detalle_foto`: detalle del producto que prueba el resultado, min 720px
- `producto_foto`: producto solo, fondo neutro, min 1080px
- `numero`: 3-6 palabras, incluye un número o tiempo
- `beneficio`: 4-8 palabras, beneficio específico
- `precio`: formato "$XX.XX"
- `cta`: 2-4 palabras
- `accent`: color de alto contraste con fondo
- `background`: color oscuro (#0B1020 a #1a1a2e)

**Instance (ejemplo concreto — skincare):**
```json
{
  "template": "result-flash",
  "slots": {
    "resultado_foto": "photos/skin-result.jpg",
    "detalle_foto": "photos/serum-drop.jpg",
    "producto_foto": "photos/serum-bottle.jpg",
    "numero": "2 semanas in",
    "beneficio": "Piel hidratada todo el día",
    "precio": "$14.99",
    "cta": "Pide el tuyo",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar `resultado_foto` + `numero` genera una nueva instancia con el mismo layout. Cambiar `accent` cambia toda la paleta derivada.

**Batch:** Procesar N productos del catálogo: cada uno genera su instance con fotos y texto del producto. Ideal para tiendas con 50+ SKUs.

**Para qué productos:** Skincare, ropa (fit), limpieza (superficie limpia), cualquier producto con resultado visible en foto.

**QC:** min 5% non-black pixels, min 2 scene changes, hook motion within 2s, precio visible en frame.

---

## Plantilla 2: "El Desafío en 3 Niveles" (Challenge Escalation)

**Concepto:** 3 niveles de dificultad escalando, cada uno resuelto. Objeción respondida. Sign-off. El viewer ve al producto "ganar" contra retos cada vez más difíciles.

**Inspiración:** Satisfying Demo (UGCLive, 24M views shears) + "old way vs new way" (30M views pressure washer). Adaptado para motion graphics sin persona real.

**Duración:** 15-20s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Hook | 0-3s | Foto nivel 1 (fácil) | "¿Puede con esto?" | Fade in + shake |
| 2. Nivel 1 | 3-6s | Foto resultado nivel 1 | "✓ Resuelto" | Checkmark bounce |
| 3. Nivel 2 | 6-10s | Foto nivel 2 (más difícil) | "Ahora esto..." | Slide in |
| 4. Nivel 2 | 10-13s | Foto resultado nivel 2 | "✓✓ También" | Doble checkmark |
| 5. Nivel 3 | 13-16s | Foto nivel 3 (el más difícil) | "Y esto..." | Zoom dramático |
| 6. Objeción | 16-18s | Texto + icono | "¿Y si se oxida? → Lavavajillas" | Fade up |
| 7. Sign-off | 18-20s | Producto + CTA | "Definitivamente consíguelo" | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `foto_nivel_1` | image | image | Foto del reto fácil |
| `foto_nivel_2` | image | image | Foto del reto medio |
| `foto_nivel_3` | image | image | Foto del reto difícil |
| `foto_resultado_1` | image | image | Foto del resultado nivel 1 |
| `foto_resultado_2` | image | image | Foto del resultado nivel 2 |
| `texto_nivel_1` | text | label | Nombre del reto 1 |
| `texto_nivel_2` | text | label | Nombre del reto 2 |
| `texto_nivel_3` | text | label | Nombre del reto 3 |
| `objecion` | text | body | La objeción ("¿Y si se oxida?") |
| `respuesta` | text | body | La respuesta ("Lavavajillas, intacto") |
| `signoff` | text | cta | Texto de cierre ("Definitivamente consíguelo") |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `foto_nivel_1/2/3`: fotos del producto enfrentando retos de dificultad creciente, min 720px cada una
- `foto_resultado_1/2`: fotos del resultado después de cada reto, min 720px
- `texto_nivel_1/2/3`: 2-4 palabras por reto
- `objecion`: la duda más común en reviews (5-8 palabras)
- `respuesta`: respuesta directa (3-6 palabras)
- `signoff`: 2-4 palabras
- `cta`: 2-4 palabras

**Instance (ejemplo — tijeras de cocina):**
```json
{
  "template": "challenge-escalation",
  "slots": {
    "foto_nivel_1": "photos/cut-cardboard.jpg",
    "foto_nivel_2": "photos/cut-chicken.jpg",
    "foto_nivel_3": "photos/cut-frozen.jpg",
    "foto_resultado_1": "photos/result-cardboard.jpg",
    "foto_resultado_2": "photos/result-chicken.jpg",
    "texto_nivel_1": "Cartón grueso",
    "texto_nivel_2": "Hueso de pollo",
    "texto_nivel_3": "Bolsa congelada",
    "objecion": "¿Y si se oxida?",
    "respuesta": "Lavavajillas. Intacto.",
    "signoff": "Definitivamente consíguelas",
    "cta": "Compra ahora",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar `foto_nivel_3` + `texto_nivel_3` sube la dificultad. Cambiar `objecion` + `respuesta` adapta a otro producto.

**Batch:** Para cada producto, generar 3 fotos de retos (o usar fotos del catálogo). Ideal para herramientas y gadgets.

**Para qué productos:** Tijeras, licuadoras, limpiadores, cualquier producto con demostración visible de fuerza/resistencia.

---

## Plantilla 3: "La Comparación Visual" (Split Proof)

**Concepto:** Split screen: izquierda "lo caro" vs derecha "este". Features premium. Reveal del precio real. El viewer ve que el producto barato hace lo mismo que el caro.

**Inspiración:** "Vs the pricey one" (UGCLive, 24M views vacuum) + "old way vs new way" (30M views). Adaptado para motion graphics sin persona real.

**Duración:** 20-25s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Hook | 0-3s | Producto solo | "¿Cuánto crees que cuesta?" | Fade in + pulse |
| 2. Split | 3-8s | Izq: foto caro + precio alto / Der: foto este + "?" | "El de $400 vs Este" | Slide in desde los lados |
| 3. Feature 1 | 8-11s | Foto feature 1 | "Misma succión" | Pill animada |
| 4. Feature 2 | 11-14s | Foto feature 2 | "Mismo filtro HEPA" | Pill animada |
| 5. Feature 3 | 14-17s | Foto feature 3 | "Misma batería" | Pill animada |
| 6. Reveal | 17-20s | Precio grande | "$89" | Scale elástico + flash + confetti |
| 7. Cierre | 20-22s | Texto | "Misma calidad. 1/4 del precio." | Fade up |
| 8. CTA | 22-24s | Botón | "Pide el tuyo" | Bounce |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `foto_caro` | image | image | Foto del producto caro (o categoría) |
| `precio_caro` | text | price | Precio del producto caro ("$400") |
| `foto_este` | image | image | Foto del producto propio |
| `feature_1` | text | body | Feature 1 compartida |
| `feature_2` | text | body | Feature 2 compartida |
| `feature_3` | text | body | Feature 3 compartida |
| `foto_feature_1` | image | image | Foto de feature 1 |
| `foto_feature_2` | image | image | Foto de feature 2 |
| `foto_feature_3` | image | image | Foto de feature 3 |
| `precio_real` | text | price | Precio real del producto |
| `cierre` | text | body | Texto de cierre ("Misma calidad. 1/4 del precio.") |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `foto_caro`: foto del producto caro o de la categoría, min 720px
- `precio_caro`: precio con símbolo, debe ser real y verificable
- `foto_este`: foto del producto propio, min 1080px
- `feature_1/2/3`: 2-4 palabras por feature
- `foto_feature_1/2/3`: fotos de cada feature en acción, min 720px
- `precio_real`: precio con símbolo, debe ser real
- `cierre`: 4-8 palabras
- `cta`: 2-4 palabras

**Instance (ejemplo — aspiradora):**
```json
{
  "template": "split-proof",
  "slots": {
    "foto_caro": "photos/vacuum-expensive.jpg",
    "precio_caro": "$400",
    "foto_este": "photos/vacuum-ours.jpg",
    "feature_1": "Misma succión",
    "feature_2": "Mismo filtro HEPA",
    "feature_3": "Misma batería",
    "foto_feature_1": "photos/suction-test.jpg",
    "foto_feature_2": "photos/hepa-filter.jpg",
    "foto_feature_3": "photos/battery-life.jpg",
    "precio_real": "$89",
    "cierre": "Misma calidad. 1/4 del precio.",
    "cta": "Pide el tuyo",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar `precio_caro` + `precio_real` actualiza la comparación. Cambiar `feature_1/2/3` adapta a otro producto.

**Batch:** Para cada producto, comparar con la categoría premium. Requiere datos de precio del competidor (o estimado).

**Para qué productos:** Dupes, productos económicos de calidad, bundles, cualquier producto con precio sorprendentemente bajo vs categoría.

---

## Plantilla 4: "La Historia en 4 Actos" (Mini Story)

**Concepto:** 4 escenas con micro-narrativa: problema → descubrimiento → uso → resultado. Prueba social. CTA. El viewer sigue una historia de transformación.

**Inspiración:** "me the second" (21M views, "me the second the new place has a dirty tub") + "partner skit" (74M views). Adaptado para motion graphics sin persona real.

**Duración:** 20-25s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Problema | 0-4s | Foto del problema | "¿Te pasa esto?" | Fade in + shake sutil |
| 2. Descubrimiento | 4-8s | Foto del producto | "Encontré esto" | Slide in + glow |
| 3. Uso | 8-14s | Foto en acción | beneficio principal | Ken Burns push + pills |
| 4. Resultado | 14-18s | Foto del resultado | "Y así quedó" | Zoom out + fade |
| 5. Prueba social | 18-21s | Estrellas + reseñas | "4.5★ · 83K reseñas" | Count up + stars |
| 6. CTA | 21-24s | Botón | "Pide el tuyo" | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `foto_problema` | image | image | Foto del problema (superficie sucia, desorden, etc.) |
| `texto_problema` | text | body | Descripción del problema |
| `foto_producto` | image | image | Foto del producto solo |
| `foto_uso` | image | image | Foto del producto en uso |
| `beneficio` | text | body | Beneficio principal |
| `foto_resultado` | image | image | Foto del resultado final |
| `texto_resultado` | text | body | Texto del resultado |
| `rating` | number | number | Calificación (4.5) |
| `reviews` | text | label | Número de reseñas ("83K reseñas") |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `foto_problema`: foto del problema real, min 720px
- `texto_problema`: 3-6 palabras, relatable
- `foto_producto`: producto solo, fondo neutro, min 1080px
- `foto_uso`: producto en acción, min 720px
- `beneficio`: 4-8 palabras
- `foto_resultado`: resultado final, min 720px
- `texto_resultado`: 3-6 palabras
- `rating`: número 1-5
- `reviews`: formato "XK reseñas" o "X,XXX reseñas"
- `cta`: 2-4 palabras

**Instance (ejemplo — organizador de cables):**
```json
{
  "template": "mini-story",
  "slots": {
    "foto_problema": "photos/messy-cables.jpg",
    "texto_problema": "¿Cables por todos lados?",
    "foto_producto": "photos/cable-organizer.jpg",
    "foto_uso": "photos/organizer-in-use.jpg",
    "beneficio": "Todo en su lugar en 30 segundos",
    "foto_resultado": "photos/clean-desk.jpg",
    "texto_resultado": "Y así quedó",
    "rating": 4.7,
    "reviews": "12K reseñas",
    "cta": "Pide el tuyo",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar `foto_problema` + `texto_problema` adapta a otro producto. Cambiar `rating` + `reviews` actualiza la prueba social.

**Batch:** Para cada producto, generar 4 fotos (problema, producto, uso, resultado). Ideal para productos de organización, limpieza, hogar.

**Para qué productos:** Organizadores, limpiadores, productos de hogar, cualquier producto con problema-solución claro.

---

## Plantilla 5: "La Revelación de Precio" (Price Drop)

**Concepto:** Tono deadpan/irónico. Features con ironía. "Y cuesta menos de lo que piensas." Precio con animación de caída. "No, no es broma." El viewer se sorprende del precio.

**Inspiración:** "Annoyed it's on sale" (UGCLive, 11.7M views) + "This is an ad" (27M views, deadpan). Adaptado para motion graphics sin persona real.

**Duración:** 15-18s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Hook deadpan | 0-3s | Producto solo, fondo oscuro | "Esto es un anuncio." | Fade in lento + zoom |
| 2. Feature 1 | 3-6s | Foto feature 1 | "Sí, tiene X." | Texto con ironía (shake) |
| 3. Feature 2 | 6-9s | Foto feature 2 | "Y también Y." | Texto con ironía |
| 4. Transición | 9-11s | Texto grande | "Y cuesta menos de lo que piensas." | Fade up + pulse |
| 5. Precio caída | 11-14s | Precio con animación | "$29.99" | Scale 1.5→1.0 + flash + shake |
| 6. "No es broma" | 14-16s | Texto | "No, no es broma." | Fade in + wiggle |
| 7. CTA | 16-18s | Botón | "Pide el tuyo antes de que suba" | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `producto_foto` | image | image | Foto del producto solo |
| `foto_feature_1` | image | image | Foto de feature 1 |
| `foto_feature_2` | image | image | Foto de feature 2 |
| `feature_1` | text | body | Feature 1 con tono irónico |
| `feature_2` | text | body | Feature 2 con tono irónico |
| `precio` | text | price | Precio real |
| `cta` | text | cta | Texto del botón con urgencia |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `producto_foto`: producto solo, fondo neutro, min 1080px
- `foto_feature_1/2`: fotos de features en acción, min 720px
- `feature_1/2`: 3-6 palabras, tono irónico/deadpan ("Sí, tiene cancelación de ruido. Y no, no es un avión.")
- `precio`: formato "$XX.XX"
- `cta`: 4-8 palabras con urgencia ("Pide el tuyo antes de que suba")
- `accent`: color de alto contraste
- `background`: color oscuro

**Instance (ejemplo — audífonos):**
```json
{
  "template": "price-drop",
  "slots": {
    "producto_foto": "photos/headphones.jpg",
    "foto_feature_1": "photos/anc-demo.jpg",
    "foto_feature_2": "photos/battery-demo.jpg",
    "feature_1": "Sí, tiene cancelación de ruido.",
    "feature_2": "Y 40 horas de batería.",
    "precio": "$39.99",
    "cta": "Pide el tuyo antes de que suba",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar `feature_1` + `feature_2` adapta el tono irónico a otro producto. Cambiar `precio` actualiza la revelación.

**Batch:** Para cada producto, escribir 2 features irónicas. Ideal para productos con precio sorprendente.

**Para qué productos:** Productos con precio sorprendentemente bajo, bundles, ofertas, cualquier producto donde el precio sea el hook principal.

---

## Resumen comparativo

| Plantilla | Duración | Beats | Slots | Para qué | Inspiración viral |
|-----------|----------|-------|-------|----------|-------------------|
| 1. Result Flash | 8-12s | 5 | 9 | Skincare, ropa, limpieza | Result First (58M) |
| 2. Challenge Escalation | 15-20s | 7 | 14 | Herramientas, gadgets | Satisfying Demo (24M) |
| 3. Split Proof | 20-25s | 8 | 14 | Dupes, económicos | Vs pricey one (24M) |
| 4. Mini Story | 20-25s | 6 | 12 | Organizadores, hogar | Me the second (21M) |
| 5. Price Drop | 15-18s | 7 | 9 | Ofertas, bundles | Annoyed sale (11.7M) |

## Cómo funcionan las plantillas en el SaaS (slots → brief → instance → vary → batch)

### 1. Slots
Cada plantilla define sus slots con tipo, rol y descripción. El vendedor solo llena esos campos en el panel. Todo lo demás (layout, animaciones, timing relativo) está bloqueado por el sistema.

### 2. Brief
El brief define qué necesita cada slot: tipo de foto, número de palabras, formato de precio, etc. El panel lo usa para mostrar la ayuda de cada campo y para validar lo que escribe el vendedor antes de renderizar.

### 3. Instance
Una instance es el registro guardado con los valores de un producto y su plantilla fijada por hash. El vendedor llena los slots en el formulario; el sistema guarda la instance y nunca le pide tocar la escena.

### 4. Vary
Botón "Crear variante": cambia uno o más slots y regenera con el mismo layout. Ej: cambiar `precio` de "$39.99" a "$29.99" genera una variante con el mismo diseño y otro precio.

### 5. Batch
Botón "Aplicar a varios productos": el vendedor elige N productos de su catálogo y el SaaS genera una instance por producto con sus fotos y textos. Ideal para tiendas con 50+ SKUs.

### Flujo del vendedor en el SaaS
```text
1. Elige plantilla (catálogo de plantillas del panel)
2. Llena los slots del formulario (fotos, textos, precio, color)
3. El sistema valida cada slot contra el brief
4. Vista previa y botón "Generar video"
5. El SaaS crea la instance, renderiza y entrega el video
```

### Flujo de batch para el vendedor
```text
1. Elige plantilla y N productos de su catálogo
2. El sistema arma una instance por producto con los datos ya guardados
3. Valida cada instance contra el brief
4. Renderiza y entrega un video por producto
```

## Diferencias con las plantillas existentes

Las plantillas existentes en el repo (`product-scenes`) son genéricas (hook → benefits → price → detail → cta). Las 5 nuevas son **específicas** para cada formato viral:

1. **Result Flash** es ultra corta (8-12s) y abre con el resultado, no con el producto.
2. **Challenge Escalation** tiene 3 niveles de dificultad escalando, no un solo demo.
3. **Split Proof** tiene split screen de comparación, no un solo producto.
4. **Mini Story** tiene 4 actos narrativos, no beneficios en pills.
5. **Price Drop** tiene tono deadpan/irónico, no un pitch directo.

Ninguna repite la estructura de otra. Cada una llama la atención de una forma diferente.

---

# Parte 2: plantillas 6 a 10 (nuevas, para el SaaS)

Estas 5 plantillas son para el panel del SaaS: el vendedor elige una, llena los slots con su producto y recibe el video. No copian ningún formato de internet ni ninguna de las 5 plantillas anteriores. Cada una usa una estructura visual que no existe en las otras.

## Plantilla 6: "La Radiografía" (Blueprint Cutaway)

**Concepto:** El producto se muestra como un plano técnico. Primero la silueta con una cuadrícula. Después tres llamadas señalan tres partes internas y explican qué hace cada una. Al final las partes se juntan y aparece el producto completo, con precio y botón. El viewer entiende cómo funciona por dentro.

**Diferencia con lo de internet y con las 5 anteriores:** no es demostración, ni comparación, ni historia, ni reseña. Es un despiece con líneas de llamada (tipo plano de ingeniería).

**Duración:** 14-18s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Silueta | 0-3s | Producto en silueta + cuadrícula técnica | "Así funciona por dentro" | Fade in + líneas de cuadrícula |
| 2. Parte 1 | 3-6s | Close-up de la parte 1 + línea de llamada | `label_parte_1` | Línea se dibuja + etiqueta aparece |
| 3. Parte 2 | 6-9s | Close-up de la parte 2 + línea de llamada | `label_parte_2` | Línea se dibuja |
| 4. Parte 3 | 9-12s | Close-up de la parte 3 + línea de llamada | `label_parte_3` | Línea se dibuja |
| 5. Ensamble | 12-15s | Producto completo iluminado | `cierre` | Piezas convergen + glow |
| 6. Precio y CTA | 15-18s | Precio grande + botón | `precio` + `cta` | Scale punch + bounce |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `producto_foto` | image | image | Foto del producto completo |
| `foto_parte_1` | image | image | Close-up de la parte 1 |
| `foto_parte_2` | image | image | Close-up de la parte 2 |
| `foto_parte_3` | image | image | Close-up de la parte 3 |
| `label_parte_1` | text | label | Nombre de la parte 1 |
| `label_parte_2` | text | label | Nombre de la parte 2 |
| `label_parte_3` | text | label | Nombre de la parte 3 |
| `hook` | text | title | Frase de entrada |
| `cierre` | text | body | Frase de ensamble |
| `precio` | text | price | Precio con símbolo |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `producto_foto`: producto completo, fondo neutro, min 1080px
- `foto_parte_1/2/3`: close-up de cada parte clave (motor, filtro, tapa, cuchilla), min 720px
- `label_parte_1/2/3`: 2-4 palabras, nombre de la parte
- `hook`: 3-6 palabras
- `cierre`: 3-6 palabras ("3 piezas. 1 resultado.")
- `precio`: formato "$XX.XX"
- `cta`: 2-4 palabras
- `accent`: color de alto contraste con el fondo
- `background`: color oscuro

**Instance (ejemplo — licuadora portátil):**
```json
{
  "template": "blueprint-cutaway",
  "slots": {
    "producto_foto": "photos/blender.jpg",
    "foto_parte_1": "photos/motor.jpg",
    "foto_parte_2": "photos/blades.jpg",
    "foto_parte_3": "photos/battery.jpg",
    "label_parte_1": "Motor 500W",
    "label_parte_2": "Cuchilla de acero",
    "label_parte_3": "Batería 4000mAh",
    "hook": "Así funciona por dentro",
    "cierre": "3 piezas. 1 resultado.",
    "precio": "$34.99",
    "cta": "Pide la tuya",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar `foto_parte_1/2/3` y `label_parte_1/2/3` adapta la plantilla a otro producto con partes visibles. Cambiar `hook` cambia el ángulo de entrada.

**Batch:** Para cada producto del catálogo, el vendedor sube 3 close-ups de partes y escribe 3 etiquetas. El SaaS arma una instance por producto.

**Para qué productos:** Electrodomésticos, gadgets, herramientas, productos con mecánica visible (licuadoras, audífonos, aspiradoras, cámaras, ventiladores).

**QC:** min 3 scene changes (una por parte), líneas de llamada visibles por al menos 2s, precio legible en el frame final.

---

## Plantilla 7: "El Marcador" (Spec Scoreboard)

**Concepto:** El producto se evalúa como un tablero de puntajes. Tres categorías suben con barras animadas y un número. Al final se muestra el puntaje total y un veredicto corto. El viewer ve números, no promesas.

**Diferencia con lo de internet y con las 5 anteriores:** no es reseña con estrellas, ni comparación de precios, ni demo. Es un marcador con barras por categoría y nota final.

**Duración:** 14-18s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Hook | 0-3s | Producto + marco de marcador | `hook` | Fade in + pulse |
| 2. Categoría 1 | 3-6s | Barra sube + número | `categoria_1` + `puntaje_1` | Bar fill + count up |
| 3. Categoría 2 | 6-9s | Barra sube + número | `categoria_2` + `puntaje_2` | Bar fill + count up |
| 4. Categoría 3 | 9-12s | Barra sube + número | `categoria_3` + `puntaje_3` | Bar fill + count up |
| 5. Total | 12-15s | Tablero final | `puntaje_total` + `veredicto` | Scale punch + flash |
| 6. Precio y CTA | 15-18s | Precio + botón | `precio` + `cta` | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `producto_foto` | image | image | Foto del producto solo |
| `categoria_1` | text | label | Categoría 1 |
| `categoria_2` | text | label | Categoría 2 |
| `categoria_3` | text | label | Categoría 3 |
| `puntaje_1` | number | number | Nota de categoría 1 (0-10) |
| `puntaje_2` | number | number | Nota de categoría 2 (0-10) |
| `puntaje_3` | number | number | Nota de categoría 3 (0-10) |
| `puntaje_total` | number | number | Nota final (0-10) |
| `hook` | text | title | Frase de entrada |
| `veredicto` | text | body | Veredicto corto |
| `precio` | text | price | Precio con símbolo |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `producto_foto`: producto solo, fondo neutro, min 1080px
- `categoria_1/2/3`: 1-2 palabras ("Batería", "Potencia", "Precio")
- `puntaje_1/2/3`: número 0-10 con un decimal
- `puntaje_total`: número 0-10 con un decimal
- `hook`: 2-5 palabras ("Le pusimos nota")
- `veredicto`: 3-5 palabras ("Vale la pena")
- `precio`: formato "$XX.XX"
- `cta`: 2-4 palabras

**Instance (ejemplo — audífonos):**
```json
{
  "template": "spec-scoreboard",
  "slots": {
    "producto_foto": "photos/headphones.jpg",
    "categoria_1": "Sonido",
    "categoria_2": "Batería",
    "categoria_3": "Precio",
    "puntaje_1": 9.0,
    "puntaje_2": 9.5,
    "puntaje_3": 10,
    "puntaje_total": 9.5,
    "hook": "Le pusimos nota",
    "veredicto": "Vale la pena",
    "precio": "$39.99",
    "cta": "Pide los tuyos",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar categorías y puntajes actualiza la evaluación. Cambiar `hook` o `veredicto` cambia el tono.

**Batch:** Para cada producto, el vendedor elige 3 categorías medibles (batería, peso, garantía, precio). El SaaS arma una instance por producto.

**Para qué productos:** Electrónica, gadgets, productos con especificaciones medibles (audífonos, power banks, aspiradoras, relojes).

**QC:** barras visibles al menos 2s, números legibles, puntaje total en el frame final.

---

## Plantilla 8: "El Mostrador Giratorio" (Pedestal Angles)

**Concepto:** El producto aparece en un pedestal como pieza de museo. Tres ángulos distintos muestran tres beneficios, cada uno con su etiqueta de catálogo. Al final se muestra una ficha con nombre, número de pieza, precio y botón.

**Diferencia con lo de internet y con las 5 anteriores:** no es unboxing, ni demostración, ni comparación. Es una ficha de museo con pedestal y etiquetas por ángulo.

**Duración:** 15-20s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Presentación | 0-3s | Pedestal vacío, el producto sube | `hook` | Slide up + glow |
| 2. Ángulo 1 | 3-7s | Foto ángulo 1 + etiqueta | `etiqueta_angulo_1` | Rotación + etiqueta fade |
| 3. Ángulo 2 | 7-11s | Foto ángulo 2 + etiqueta | `etiqueta_angulo_2` | Rotación |
| 4. Ángulo 3 | 11-15s | Foto ángulo 3 + etiqueta | `etiqueta_angulo_3` | Zoom + etiqueta fade |
| 5. Ficha | 15-18s | Ficha de catálogo | `nombre_pieza` + `numero_pieza` + `precio` | Panel card slide up |
| 6. CTA | 18-20s | Botón | `cta` | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `foto_angulo_1` | image | image | Foto del ángulo 1 (frente) |
| `foto_angulo_2` | image | image | Foto del ángulo 2 (lado) |
| `foto_angulo_3` | image | image | Foto del ángulo 3 (detalle) |
| `etiqueta_angulo_1` | text | label | Beneficio del ángulo 1 |
| `etiqueta_angulo_2` | text | label | Beneficio del ángulo 2 |
| `etiqueta_angulo_3` | text | label | Beneficio del ángulo 3 |
| `nombre_pieza` | text | title | Nombre del producto en la ficha |
| `numero_pieza` | text | label | Número de pieza ("Pieza Nº 01") |
| `hook` | text | title | Frase de entrada |
| `precio` | text | price | Precio con símbolo |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `foto_angulo_1/2/3`: producto desde 3 ángulos distintos con fondo consistente, min 720px
- `etiqueta_angulo_1/2/3`: 2-4 palabras, beneficio de ese ángulo
- `nombre_pieza`: 2-4 palabras
- `numero_pieza`: formato "Pieza Nº 01"
- `hook`: 2-5 palabras ("Esta es la pieza")
- `precio`: formato "$XX.XX"
- `cta`: 2-4 palabras

**Instance (ejemplo — lámpara de escritorio):**
```json
{
  "template": "pedestal-angles",
  "slots": {
    "foto_angulo_1": "photos/lamp-front.jpg",
    "foto_angulo_2": "photos/lamp-side.jpg",
    "foto_angulo_3": "photos/lamp-detail.jpg",
    "etiqueta_angulo_1": "Luz cálida regulable",
    "etiqueta_angulo_2": "Base antideslizante",
    "etiqueta_angulo_3": "Carga USB-C",
    "nombre_pieza": "Lámpara Luma",
    "numero_pieza": "Pieza Nº 01",
    "hook": "Esta es la pieza",
    "precio": "$24.99",
    "cta": "Pide la tuya",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar las 3 fotos y etiquetas adapta la pieza a otro producto. Cambiar `nombre_pieza` y `numero_pieza` cambia la ficha.

**Batch:** Para cada producto, el vendedor sube 3 fotos desde ángulos distintos. El SaaS arma una instance por producto.

**Para qué productos:** Decoración, accesorios, gadgets, productos con buen diseño visible (lámparas, relojes, estuches, tazas, joyería).

**QC:** min 3 scene changes, etiquetas legibles, ficha final con precio.

---

## Plantilla 9: "La Ecuación" (Formula Builder)

**Concepto:** El producto se presenta como una ecuación visual. Tres características entran una a una con un signo "+" y al final aparece un signo "=" con el resultado. El viewer suma las partes y entiende el valor.

**Diferencia con lo de internet y con las 5 anteriores:** no es historia de problema y solución, ni demo, ni comparación. Es una suma animada de características que termina en un resultado.

**Duración:** 12-16s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Hook | 0-3s | Signo "?" grande | `hook` | Fade in + zoom |
| 2. Término 1 | 3-5s | Foto feature 1 + "+" | `termino_1` | Slide in + plus bounce |
| 3. Término 2 | 5-7s | Foto feature 2 + "+" | `termino_2` | Slide in + plus bounce |
| 4. Término 3 | 7-9s | Foto feature 3 | `termino_3` | Slide in |
| 5. Igual | 9-12s | Producto con brillo + "=" | `resultado` | Flash + scale |
| 6. Precio y CTA | 12-15s | Precio + botón | `precio` + `cta` | Punch + bounce |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `foto_termino_1` | image | image | Close-up de la feature 1 |
| `foto_termino_2` | image | image | Close-up de la feature 2 |
| `foto_termino_3` | image | image | Close-up de la feature 3 |
| `foto_resultado` | image | image | Foto del producto en uso o resultado |
| `termino_1` | text | label | Feature 1 |
| `termino_2` | text | label | Feature 2 |
| `termino_3` | text | label | Feature 3 |
| `resultado` | text | body | Resultado de la ecuación |
| `hook` | text | title | Frase de entrada |
| `precio` | text | price | Precio con símbolo |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `foto_termino_1/2/3`: close-up de cada característica, min 720px
- `termino_1/2/3`: 1-3 palabras
- `foto_resultado`: producto en uso o resultado final, min 1080px
- `resultado`: 3-5 palabras
- `hook`: 2-5 palabras ("¿Qué tiene dentro?")
- `precio`: formato "$XX.XX"
- `cta`: 2-4 palabras

**Instance (ejemplo — power bank plegable):**
```json
{
  "template": "formula-builder",
  "slots": {
    "foto_termino_1": "photos/battery-10000.jpg",
    "foto_termino_2": "photos/usb-c-cable.jpg",
    "foto_termino_3": "photos/folded.jpg",
    "foto_resultado": "photos/pocket-use.jpg",
    "termino_1": "Batería 10.000mAh",
    "termino_2": "Cable incluido",
    "termino_3": "Plegable",
    "resultado": "= Cabe en tu bolsillo",
    "hook": "¿Qué tiene dentro?",
    "precio": "$27.99",
    "cta": "Pide el tuyo",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar los 3 términos y fotos adapta la ecuación a otro producto. Cambiar `resultado` cambia la promesa final.

**Batch:** Para cada producto, el vendedor elige 3 características y 1 foto de resultado. El SaaS arma una instance por producto.

**Para qué productos:** Electrónica, accesorios, kits, productos con varias características que se suman (power banks, sets de viaje, utensilios).

**QC:** los 3 signos "+" visibles, el signo "=" visible, resultado legible, precio en el frame final.

---

## Plantilla 10: "La Báscula" (Value Scale)

**Concepto:** Una balanza visual muestra a la izquierda lo que pagas y a la derecha lo que recibes. El producto entra primero y la balanza se equilibra. Después entran los extras incluidos (accesorios, garantía, envío) y la balanza se inclina hacia lo que recibes. Cierre con veredicto, precio y botón.

**Diferencia con lo de internet y con las 5 anteriores:** no es split de dos productos, ni comparación de precios, ni historia. Es una balanza de valor con extras que se van sumando al plateau.

**Duración:** 15-18s

**Beats:**

| Beat | Timing | Visual | Texto | Animación |
|------|--------|--------|-------|-----------|
| 1. Hook | 0-3s | Balanza vacía, precio a la izquierda | `hook` + `precio` | Fade in + balanza se inclina a la izquierda |
| 2. Producto | 3-6s | Producto entra a la derecha | `texto_item_1` | Slide in + se equilibra |
| 3. Extra 1 | 6-9s | Extra 1 entra a la derecha | `texto_item_2` | Slide in + se inclina a la derecha |
| 4. Extra 2 | 9-12s | Extra 2 entra a la derecha | `texto_item_3` | Slide in |
| 5. Extra 3 | 12-15s | Extra 3 entra a la derecha | `texto_item_4` | Slide in + glow |
| 6. Veredicto y CTA | 15-18s | Veredicto + botón | `veredicto` + `cta` | Bounce + glow |

**Slots:**

| Slot | Tipo | Rol | Descripción |
|------|------|-----|-------------|
| `precio` | text | price | Precio del lado izquierdo |
| `foto_producto` | image | image | Foto del producto solo |
| `foto_item_2` | image | image | Foto del extra 1 |
| `foto_item_3` | image | image | Foto del extra 2 |
| `foto_item_4` | image | image | Foto del extra 3 |
| `texto_item_1` | text | label | Nombre del producto en la balanza |
| `texto_item_2` | text | label | Extra 1 |
| `texto_item_3` | text | label | Extra 2 |
| `texto_item_4` | text | label | Extra 3 |
| `hook` | text | title | Frase de entrada |
| `veredicto` | text | body | Frase de cierre |
| `cta` | text | cta | Texto del botón |
| `accent` | color | accent | Color de acento |
| `background` | color | background | Color de fondo |

**Brief:**
- `precio`: formato "$XX.XX"
- `foto_producto`: producto solo, fondo neutro, min 1080px
- `foto_item_2/3/4`: fotos de los extras incluidos, min 720px
- `texto_item_1/2/3/4`: 1-3 palabras
- `hook`: 2-5 palabras ("Esto es lo que pagas")
- `veredicto`: 3-5 palabras ("Más valor por menos")
- `cta`: 2-4 palabras

**Instance (ejemplo — set de cocina):**
```json
{
  "template": "value-scale",
  "slots": {
    "precio": "$24.99",
    "foto_producto": "photos/kitchen-set.jpg",
    "foto_item_2": "photos/spatula.jpg",
    "foto_item_3": "photos/spoon.jpg",
    "foto_item_4": "photos/warranty-card.jpg",
    "texto_item_1": "El set",
    "texto_item_2": "Espátula",
    "texto_item_3": "Cuchara",
    "texto_item_4": "Garantía 1 año",
    "hook": "Esto es lo que pagas",
    "veredicto": "Más valor por menos",
    "cta": "Pide el tuyo",
    "accent": "#22D3EE",
    "background": "#0B1020"
  }
}
```

**Vary:** Cambiar los extras incluidos y el precio actualiza la balanza. Cambiar `veredicto` cambia el cierre.

**Batch:** Para cada producto, el vendedor lista los extras reales incluidos (cables, funda, garantía, envío). El SaaS arma una instance por producto.

**Para qué productos:** Bundles, kits, productos con accesorios incluidos (sets de cocina, viaje, limpieza, herramientas).

**QC:** balanza visible inclinándose en al menos 2 frames, items legibles, precio en el frame final.

---

## Resumen de las 5 plantillas nuevas (6-10)

| Plantilla | Duración | Beats | Slots | Estructura visual única | Para qué |
|-----------|----------|-------|-------|-------------------------|----------|
| 6. La Radiografía | 14-18s | 6 | 13 | Plano técnico con líneas de llamada | Electrodomésticos, gadgets |
| 7. El Marcador | 14-18s | 6 | 14 | Tablero con barras y nota final | Electrónica, specs medibles |
| 8. El Mostrador Giratorio | 15-20s | 6 | 13 | Pedestal de museo con etiquetas por ángulo | Diseño, accesorios |
| 9. La Ecuación | 12-16s | 6 | 13 | Suma animada que termina en resultado | Multi-feature, kits |
| 10. La Báscula | 15-18s | 6 | 14 | Balanza de valor con extras | Bundles, sets |

## Implementación en el repositorio

Cada plantilla existe como dato en `nakkash/templates/<slug>.json` (slots, brief, beats y QC).

- **Motor:** `nakkash/reelvidra_q20i/build_template.py --template <slug> --instance <instance.json> --work <dir> --out build/scene.json --platform tiktok --size 1080x1920` arma la escena nakkash por beats, con la zona segura de la plataforma y la escala de la resolución.
- **Catálogo:** la migración `migrations/system/0021_slot_templates.sql` crea la columna `templates.slots` e inserta las 10 plantillas activas (con `capabilities` de formatos 9:16, 4:5, 1:1 y 16:9 hasta 4K).
- **API:** `GET /api/templates` devuelve `slots` de cada plantilla (o `null` si no tiene o está corrupto).
- **Panel:** al elegir una plantilla con slots, el formulario de Producto sustituye los campos genéricos (nombre, descripción, precio, beneficios y fotos) por los campos de esa plantilla (foto, texto, número, color) con el brief de cada campo. Al crear, envía los `slots` en el payload; los campos genéricos que exige la API se derivan de los slots.
- **Guía de nicho:** el formulario muestra el nicho de la plantilla (`category`) y el brief de cada slot; las guías por nicho están en esta carpeta (`skincare.md`, `cocina.md`, `hogar.md`, `gadgets.md`, `moda.md`, `herramientas.md`).
- **Verificación en CI:** `.github/workflows/render-proportions-check.yml` ejecuta `reelvidra_q20i/verify_layouts.py`, que construye la escena Q20i en los 16 tamaños y cada plantilla en las 4 proporciones (TikTok, Facebook, YouTube), pasa `nakkash check --strict` y renderiza un frame de muestra por proporción y plantilla.

## Por qué estas 5 no se parecen a lo de internet ni a las 5 locales

Formatos virales que sí existen en internet y que estas 5 NO usan: partner skit, result first, old way vs new way, deadpan "this is an ad", satisfying demo, empties, "me the second" meme, unboxing, reseña/testimonial, POV, problem call-out, bold claim, social proof, price/deal hook, talking to camera.

| Plantilla nueva | Estructura visual | No se parece a |
|-----------------|-------------------|----------------|
| 6. La Radiografía | Despiece con líneas de llamada | Demo, historia, comparación |
| 7. El Marcador | Marcador con barras y nota | Reseña con estrellas, precio |
| 8. El Mostrador Giratorio | Ficha de museo por ángulos | Unboxing, catálogo plano |
| 9. La Ecuación | Suma de features con signos + y = | Lista de beneficios, historia |
| 10. La Báscula | Balanza que se inclina con extras | Split de dos productos, precio |

Y frente a las plantillas locales 1-5: ninguna repite su estructura. La 1 abre con el resultado, la 2 escala dificultad, la 3 compara dos productos, la 4 cuenta una historia y la 5 hace una revelación deadpan del precio. Las nuevas 6-10 usan plano técnico, marcador, pedestal, ecuación y balanza.
