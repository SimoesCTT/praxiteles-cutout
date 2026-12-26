# Praxiteles — background remover

![Praxiteles — golden bust, the background dissolving away, corn emblem](docs/cover.png)

**Cut the subject out of any photo, offline on your own machine. Your
photos never leave your computer.**

Praxiteles of Athens was the sculptor who freed the figure from the
stone — the Aphrodite of Knidos, Hermes and the infant Dionysus, the
famous S-curve. This Praxiteles frees the figure from the photograph:
people, products, pets and objects lifted cleanly off their backgrounds,
hair and fine edges kept, as a transparent PNG.

Praxiteles is a Rust command-line tool running a 44-million-parameter
segmentation model locally — the lite member of its family, about a
fifth the size of the full model, built for clean edges at 1024×1024.

Landing page: https://simoesctt.github.io/praxiteles-cutout/
Model card: https://github.com/SimoesCTT/praxiteles-model

## Pricing — pay to use

| | Free demo | Praxiteles Pro — US$9/month |
|---|---|---|
| Images | 1 at a time, 3 a day | Batch: many images or a whole folder |
| Output size | Up to 1024 px on the long side | Full resolution |
| Background | Transparent | Transparent, white, black or any colour |
| Mask export | — | Alpha mask PNG alongside the cutout |
| Daily limit | 3 images | None |

**Subscribe to Praxiteles Pro (US$9/month):** [Stripe checkout](https://buy.stripe.com/00w7sEfL92lH93PfibbbG0A) or [Payhip](https://payhip.com/b/jJzEp). Your monthly unlock code is emailed after payment.

After payment you are emailed a monthly unlock code:

```bash
praxiteles unlock YOUR-CODE
praxiteles status
```

A code unlocks Pro until the end of its month; a fresh code is emailed on
each renewal. Support: amexsimoes@gmail.com. No refunds.

## Install

```bash
git clone https://github.com/SimoesCTT/praxiteles-cutout
cd praxiteles-cutout
cargo install --path .     # builds the Rust binary: praxiteles
praxiteles setup           # one-time download: model (183 MB) + inference runtime
```

`setup` checksum-verifies the model before installing it. After that,
Praxiteles works fully offline. Input: png, jpg, webp, bmp and gif.
Output: PNG.

## Use

```bash
# Free demo: one photo, transparent PNG
praxiteles cutout portrait.jpg
praxiteles cutout portrait.jpg -o portrait-cutout.png

# Pro: product shots on white, a whole folder at once
praxiteles cutout product.jpg --background white
praxiteles cutout photos/ --output-dir cutouts/
praxiteles cutout portrait.png --mask        # also save the alpha mask
praxiteles cutout car.jpg --background '#d4af37'
```

## The model in numbers

Published figures for the underlying model (sources in
`ATTRIBUTION.md`), cited as published, not Praxiteles' independent
testing:

| | Parameters | Weights | Working size |
|---|---:|---:|---:|
| **Praxiteles' model (lite)** | **44.4M** | **183 MB** | **1024×1024** |
| Full-size model of the same family | ~220M | ~444 MB | 1024×1024 |

The lite model is about a fifth the parameters of the full model while
keeping the same bilateral-reference design for fine structures — hair
strands, fur, wires, mesh. Third-party measurements put it at roughly
74 ms per image on an RTX 4090 and about 2.3 seconds per image on
CPU (two threads, Apple M4, third-party measurement);
your machine will differ. The mask is computed at 1024×1024 and scaled
to your photo, so very large photos get a mask of that detail level —
the cutout itself is full resolution in Pro.

### Honest limits

- One subject region is kept: the salient foreground. Busy group scenes
  and transparent objects (glass, veils) are the hard cases for every
  background remover, this one included.
- Memory: third-party CPU measurements put peak RAM at about 4.9 GB
  per cutout; a machine with 8 GB or more is recommended.
- `setup` needs an internet connection once (model + runtime download);
  cutouts themselves are offline.
- Prebuilt runtime fetching covers Linux and macOS (x64 and arm64).
  On other platforms, point `PRAXITELES_RUNTIME_LIB` at the inference runtime
  shared library (version 1.31).

## Licence

- **Praxiteles wrapper code** (this repo): Source-Available Licence 1.0 —
  individual use open; Linux distributions may not package or redistribute
  without prior written permission. See `LICENSE`.
- **Underlying model weights**: MIT Licence, full text in
  `LICENSE-MODEL.md`, attribution in `ATTRIBUTION.md`. Commercial use of
  the weights is permitted under MIT with the copyright notice kept.

## Support

amexsimoes@gmail.com — Americo Simoes (OLYSSIPO).
