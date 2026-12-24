# Pricing

Prices are configured as USD per million tokens. Input, output, and optional cached-input rates are calculated independently. The formula is `tokens / 1,000,000 * rate`. A missing price produces `priced: false` and an `unknown-pricing` diagnostic.

Pricing is deliberately not auto-downloaded. Providers change rates and may have regional, tiered, or subscription semantics. Users should record the source and date of local price entries in their own config or a future catalog metadata field.
