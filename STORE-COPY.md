# Praxiteles — store copy and checkout spec

## Live checkout links (wired 2026-12-26)
- Stripe: https://buy.stripe.com/00w7sEfL92lH93PfibbbG0A
- Payhip: https://payhip.com/b/jJzEp

Browser tasks for the parent agent (Stripe/Payhip cannot be done by the
build subagent). No upstream model branding in any store copy — the
model name belongs only in ATTRIBUTION.md / LICENSE-MODEL.md.
No refund policy wording anywhere. Support amexsimoes@gmail.com.

## Stripe (Singapore account) — browser task for parent agent
- Product: Praxiteles Pro
- Price: US$9.00 / month, recurring subscription, billed monthly
- Description: Praxiteles Pro — batch background removal offline on your
  own machine, full-resolution cutouts, white/black/colour backgrounds,
  mask export, no daily limit. Monthly unlock code emailed after
  payment. Support amexsimoes@gmail.com. No refunds.
- After creation: put the buy.stripe.com URL into `src/main.rs`
  (STRIPE_PRO_URL), README.md and docs/index.html, push, verify the
  checkout page shows US$9/month. No payment.

## Payhip (payhip.com/SimoesCTT) — browser task for parent agent
- Title: Praxiteles — Background Remover (Pro)
- Price: US$9/month subscription if Payhip memberships allow; otherwise
  US$9 digital product for one month of Pro, stated plainly. Do not
  invent a different price without Americo.
- Cover: docs/payhip-cover.png (1600×1600). Gallery: docs/cover.png,
  docs/logo.png.
- File delivered: praxiteles-cutout zip (repo archive) — or link-only
  product pointing to GitHub if Payhip allows. Unlock code emailed after
  payment (codes are private, never in the delivered file; the private
  list is ~/workspace/your_files/Praxiteles-Pro-codes-PRIVATE.txt).
- No refund policy wording. Support amexsimoes@gmail.com.
- After creation: put payhip.com/b/... into src/main.rs (PAYHIP_URL),
  README.md, docs/index.html, push, verify the live page.

## Listing copy (Payhip / stores)
Praxiteles — background remover, offline on your own machine. Your
photos never leave your computer.

People, products, pets and objects lifted cleanly off their backgrounds,
hair and fine edges kept, as transparent PNGs. Free demo: one image at
a time, 3 a day, up to 1024 px. Praxiteles Pro (US$9/month): batch a
whole folder, full-resolution output, white/black/colour backgrounds,
mask export, no daily limit. Monthly unlock code emailed after payment.

Built around a 44-million-parameter segmentation model — about a fifth
the size of the full-size model of its family — working at 1024×1024
for clean edges on hair, fur and fine detail.

Install: Rust binary from GitHub (`cargo install --path .`), then
`praxiteles setup` (one-time model download, checksum-verified).
Support amexsimoes@gmail.com. No refunds.
