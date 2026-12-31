# Product

<!-- impeccable:product-schema 1 -->

## Platform

ios

iPhone first, then iPad and Mac, with a companion Apple Watch app. Native SwiftUI; the
architecture is an open ADR ([#2](https://github.com/kafkade/umbel/issues/2)).

## Users

People who keep house plants, and later a home garden, and want help remembering their
care without an app that nags, upsells or locks their data in. First the owner, who
keeps 15 to 20 house plants and shares their care with their husband, on two iPhones
with different Apple accounts.

## Product Purpose

Help people care for their plants: know what needs care today, log it in one gesture,
and get reminders that adapt to what each plant actually needs. Success: the owner's
plants are cared for on time without a rigid schedule, the owner and their husband never
water the same plant twice, and nothing about their plants leaves their devices
unencrypted.

## Positioning

Plant-care apps such as Planta lock core features behind a subscription, need an
account, keep rigid schedules that don't learn from what you see, and feel cluttered.
umbel is "Care for your house plants and garden. Free and open source.": care that
listens, a calm design, shared care for two with no account, and your data kept on your
devices, encrypted and exportable. AGPL-3.0, free, with no premium tier.

## Operating Context

Opened for a minute or two most days: check Today, water, log it, maybe take a photo.
Visited at length occasionally: adding a plant, looking back at its history. Two people
may use it for the same plants on their own phones. Notifications at most once a day.

## Capabilities and Constraints

See `docs/concept.md` for the analysis, the v1 scope (V1-1 to V1-9) and the decisions
log, and `docs/roadmap.md` for the stages.

- No account, no umbel server, no analytics; the person's data is never sold or shared.
- All data encrypted at rest through kafkade-core; backups, export and deletion too.
- House plants only in v1; the garden later.
- No code or care data copied from other apps.
- Name: **umbel**, pending a clearance check
  ([#6](https://github.com/kafkade/umbel/issues/6)). Names with a "k" are ruled out for
  new kafkade apps.

## Brand Commitments

- A kafkade app following the kafkade app brand: name all lowercase everywhere; the
  endorsement "by kafkade"; the ember dot (`#AF3029`, `#D14D41` on dark) doing a job in
  the mark; one tile colour per app, never another app's; the superellipse tile on the
  1024 grid.
- umbel's tile colour is Leaf `#8FB573` (custom, not Flexoki), ink `#282726`.
- The mark: three uneven stalks fanning out from one point, cut from paper and lit from
  above; the middle stalk reaches the newest bud, the ember dot. The app icon is the
  Icon Composer document `brand/assets/app-icon/umbel.icon`. The mark is drawn in
  kafkade's private brand repository and only the generated files are copied into
  `brand/`; see `brand/brand-guidelines.md`.
- Owner's taste references: the Bob Fosse aesthetic, and the app icons of Zed, Claude,
  Affinity, Monarch, Arc (The Browser Company) and Readwise, and the Misen cookware
  brand.

## Evidence on Hand

No users, testimonials or benchmarks yet; don't invent any. The owner's frustrations
with Planta are recorded in `docs/concept.md`.

## Product Principles

1. Care that listens: adapt to the plant and the person, never nag.
2. Calm and fluid: one Today list, one gesture, no clutter.
3. Free for everyone, with no account.
4. Private by construction: your data stays yours, encrypted, exportable, never sold.
