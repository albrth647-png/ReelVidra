# Golden frames (Q20i)

Reference frames for bit-for-bit regression checks.

Generate with:

```
nakkash sheet reelvidra_q20i/build/scene.json --frames 9 --out reelvidra_q20i/golden
```

Compare a new render against them with:

```
nakkash diff reelvidra_q20i/build/scene.json --reference reelvidra_q20i/golden
```
