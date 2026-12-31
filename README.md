<!-- markdownlint-disable MD033 MD041 -->
<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/assets/umbel-lockup-horizontal-night.svg">
    <img alt="umbel" src="brand/assets/umbel-lockup-horizontal-paper.svg" width="300">
  </picture>
</h1>
<!-- markdownlint-enable MD033 MD041 -->

> umbel — care for your house plants and garden. Free and open source, by kafkade.

**Status: alpha in progress.** The first version, v1: daily care, is built and being
tested; there is no app to install yet. It's planned in [docs/concept.md](docs/concept.md);
the order of work is the [roadmap issue](https://github.com/kafkade/umbel/issues/55).

## What it will do

- **Today:** one calm list of what your plants need. Done, snooze or skip in one
  gesture.
- **Care that listens:** tell umbel the soil is still damp and it moves the next date.
  Each plant's rhythm is learned from its history and follows the seasons.
- **A history for every plant:** a care log and a photo timeline.
- **A care library** written from credited sources, which you can override for your plant.
- **Calm reminders:** at most one a day, only when something is due.

Later: care shared by two people on their own phones, with no account; the Apple Watch,
iPad and Mac; a growing care library; and the garden. See the
[roadmap](docs/roadmap.md).

## Privacy

umbel has no account, no server, no ads and no analytics, and never sells or shares your
data. Your plants, history and photos stay on your devices, encrypted, and you can back
them up, export them in open formats, or delete them.

## Requirements

iPhone first; iPad, Mac and Apple Watch later. Distributed free through the App Store.

## Documents

| Document | What it covers |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Users, purpose, positioning, principles |
| [docs/concept.md](docs/concept.md) | Why umbel, what it does better, v1 scope, decisions |
| [docs/roadmap.md](docs/roadmap.md) | Stages, releases and how issues are marked |
| [docs/research/](docs/research/) | Care data sources and licences; the science of plant care |
| [docs/adr/](docs/adr/) | Architecture decisions |
| [DESIGN.md](DESIGN.md) | The app's visual system: The Garden Catalogue |
| [docs/design/](docs/design/README.md) | Mockups of Today and the plant page, and how they were chosen |
| [brand/brand-guidelines.md](brand/brand-guidelines.md) | The name, mark and icons, and how to use them |
| [AGENTS.md](AGENTS.md) | How AI agents work in this repository |

## License

[AGPL-3.0-only](LICENSE). Anyone who distributes a changed version must offer its
source. The names and logos aren't part of the licence; see
[TRADEMARKS.md](TRADEMARKS.md).

## Acknowledgments

Bricolage Grotesque, bundled with the app in `apple/umbel/Resources/Fonts/`, is under the
SIL Open Font License 1.1.

---

_Built by [kafkade](https://github.com/kafkade)._
