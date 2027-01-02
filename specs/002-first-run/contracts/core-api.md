# Contract: the core API for the first run (UmbelKit)

What this spec adds to [spec 001's core API](../../001-v1-daily-care/contracts/core-api.md).
Same conventions: one `actor`, async methods, typed errors; this is the contract the
tests hold, not the generated code. Nothing else in the API changes.

## Settings

| Call | Result | Errors |
| --- | --- | --- |
| `settings() -> Settings` | as in spec 001, plus `firstRunFinished: Bool`, computed by `umbel-core` ([data-model.md](../data-model.md#when-the-first-run-is-finished)) | as in spec 001 |
| `chooseFirstRunHemisphere(hemisphere)` | writes `hemisphere` and `first_run = started` in one transaction; if `first_run` is already `done`, writes only the hemisphere | `cantWrite`, `storageFull` (nothing written) |
| `finishFirstRun()` | writes `first_run = done`; calling it again changes nothing | `cantWrite`, `storageFull` (the first run stays unfinished) |
| `setHemisphere(hemisphere)` | unchanged: Settings and the hemisphere-only step use it; doesn't touch `first_run` | as in spec 001 |

## Region

| Call | Result | Errors |
| --- | --- | --- |
| `suggestedHemisphere(region: String) -> Hemisphere?` | `north` or `south` from `umbel-core`'s region table; `nil` for a code across the equator, a world region, an unknown or empty code. Pure: no library, no I/O, nothing stored | none |

The app passes `Locale.current.region?.identifier ?? ""`. The region code isn't logged
and doesn't reach the library.

## Adding the first plant

No new call: the add-plant step uses `addPlant(...)` exactly as spec 001's add flow, then
`finishFirstRun()`. If the app stops between the two, `settings().firstRunFinished` is
already `true` because the library has a plant.

## Boundary rules

As spec 001 and [ADR 0001](../../../docs/adr/0001-app-architecture.md): called off the
main actor, panics become errors, and the core returns data (the suggested hemisphere,
the finished flag) that Swift words.
