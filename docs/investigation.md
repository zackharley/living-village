# M19 • What changed for Peter, Hugh and Edith?

[Open Investigate](https://zackharley.github.io/living-village/#investigate) and choose a villager. In each village Margaret lends the smith one coin in one version and refuses in the other. Both start at 10:00 on day 180. We change only Margaret’s trust in the smith, from 59 to 60, just enough to allow the loan.

## Peter’s village (6)

Peter could afford dinner. At 00:12 one stall was empty and the other had one loaf. Add a loaf to the empty stall and Peter eats. Take the loaf away in the other version and Peter goes hungry. Peter’s action or location differed at 308 of 720 hourly checks. He ended the month with 249 coins after the loan and 237 after the refusal. The replay explains that first meal. It does not explain the entire balance difference.

For 43 of 46 bystanders, swapping bread alone reversed their first different action in both directions. For Hugh, changing whether the market was hiring did the same. Thomas and Alan behaved differently at the workshop and the cause remains unresolved. These villagers did not necessarily affect each other in that order.

## Edith’s village (69)

Edith took paid work when the tool stall was empty. In the other version she bought tools when the job was gone. Offering the kit changed her decision in the first version. Removing it in the second left the job unavailable. Swapping both supplies and the vacancy reversed both outcomes.

## All 100 villages

Among 4,600 bystanders, 790 differed at one or more hourly checks. The first difference reversed in both directions for 378 when we swapped bread and 37 when we changed job availability. Another three needed the joint test of tools and job availability for a two-way match. For 372 we have no such explanation. These are results for specific decisions, not proof of a complete causal chain.

## How to reproduce

Run `python3 observatory/build.py` or `cargo run --locked --release --example investigate` for the raw JSON. The [individual evidence](../results/m19/evidence.json) lists the loan version first in every pair. The [supply study](../results/m19/resources.csv) compares six conditions for each seed, 0 through 99. The [earlier hourly study](../results/m19/runs.csv) is retained separately.

- Exclude the player, Margaret, William and the smith in the queue. Compare each remaining person’s activity, location and destination after scheduled turns. Carry the previous state forward until the next turn. The hourly count samples those same fields once an hour. It can miss brief differences.
- For simultaneous first differences, replay each side from immediately before the turn, replacing one market stock level or opening or closing the job for this turn. When tools and job availability both differ, test both together. A match requires the other action, place and destination. Equal inputs and untested swaps have false flags. A replay never feeds back into the continuing village.
- Minute zero is 10:00 on the first day. Supply and hiring are recorded before the turn. Coins and hunger are recorded afterwards. Failed meals count turns recorded as no food. Earlier differences in beliefs or cash may precede a visible change.
- Supply experiments start after the initial queue at 10:10. Top up to 10 or 150 units then and at hourly boundaries. Below 50 units the price is three coins instead of one. The earlier bread study starts at 10:00. Neither study fully separates price from scarcity.
- All 46 bystanders bought bread across each normal pair. An average of 6.52 bought tools. Farmers currently need no tools to harvest. Indirect effects through crop production remain untested.
