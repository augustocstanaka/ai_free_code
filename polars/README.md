# Polars Learning Track (AI-free)

A self-guided track for learning [Polars](https://pola.rs), built around this repo's
"AI-free" rule: **the comments are the only input — you type every line of code
yourself** and verify behavior by running it in VS Code.

## Setup (already done)

```bash
uv add polars                             # adds polars to pyproject.toml
uv run python polars/generate_data.py    # creates polars/data/*.csv (run once)
```

## How to work through an exercise

1. Open a file from `exercises/` in VS Code.
2. Read the TODO comment, then type the code **below it yourself** — no copy-paste.
3. Run it: press **F5**, or from a terminal at the repo root:
   ```bash
   uv run python polars/exercises/01_first_dataframe.py
   ```
4. Check the printed output against what you expected. If something surprises
   you, that's the best kind of learning moment — dig into it.
5. Finish the THINKING question at the bottom of each file (answer as a comment).

## The track

| #  | File                                          | Topics                                        |
|----|-----------------------------------------------|-----------------------------------------------|
| 01 | `exercises/01_first_dataframe.py`            | Creating DataFrames, shape/dtypes/head/tail   |
| 02 | `exercises/02_reading_data.py`               | read_csv vs scan_csv (lazy), describe         |
| 03 | `exercises/03_selecting_and_filtering.py`    | select, with_columns, boolean filters         |
| 04 | `exercises/04_sorting_unique_and_nulls.py`   | sort, unique, null handling                   |
| 05 | `exercises/05_groupby_aggregation.py`        | group_by + agg, aliases                       |
| 06 | `exercises/06_joins.py`                      | inner/left/semi/anti joins, profit calc       |
| 07 | `exercises/07_expressions_when_then.py`      | when/then/otherwise, `.over()` windows        |
| 08 | `exercises/08_strings_dates_mini_project.py` | str/dt methods + final report project         |

## Ground rules

- **Type, don't paste.** Muscle memory is half the learning.
- Run after every single TODO — small feedback loops beat big rewrites.
- Break things on purpose in `scratch/playground.py`. That folder is yours.
- When stuck: read the error message first, then the docs:
  - User guide: https://docs.pola.rs/user-guide/
  - API reference: https://docs.pola.rs/api-reference/stable/

## Data

`generate_data.py` builds two synthetic files in `data/` (gitignored):

- `sales.csv` — ~600 orders from 2024 (`order_id`, `date`, `customer_id`,
  `product_id`, `region`, `channel`, `quantity`, `unit_price`)
- `products.csv` — 20 products (`product_id`, `product_name`, `category`, `cost`)

Tweak the seed or row counts in the script and re-run whenever you want fresh data.