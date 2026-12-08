"""
Exercise 04 — Sorting, unique values, and nulls
===============================================

Concepts:
    - sort (and sorting descending)
    - unique / n_unique
    - is_null, fill_null, drop_nulls on a small "messy" DataFrame

The first half uses an inline messy dataset — no CSV needed there.
"""

import polars as pl

# A small messy dataset — run the file first so you can experiment:
messy = pl.DataFrame(
    {
        "city": ["Lisbon", "Porto", None, "Lisbon", "Braga", None],
        "visits": [10, 5, 7, None, 3, 8],
    }
)

# ---------------------------------------------------------------------
# TODO 1 — Print `messy`, then count how many nulls each column has.
#          Hint: .null_count() on the DataFrame, or build it per column
#          with select + is_null().sum()
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — Fill the null in `visits` with the MEAN of visits, and fill
#          the null `city` values with "Unknown". Do both in one
#          .with_columns(...) call.
#          Hint: pl.col("visits").fill_null(pl.col("visits").mean())
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Alternative approach: drop rows containing any null instead.
#          Build `messy_clean` with .drop_nulls() and print its shape
#          vs the original. Which approach would you pick for real data?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — Back to sales: load polars/data/sales.csv as df_sales, then:
#          a) sort by unit_price, highest first   Hint: .sort(..., descending=True)
#          b) show only the top 5 rows            Hint: chain .head(5)
#          c) how many distinct customers?        Hint: n_unique
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — List every distinct region in the data (one row each).
#          Hint: .select("region").unique() or get_column + unique
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): what's the difference between calling
# unique() on the whole DataFrame vs selecting one column first?
# ---------------------------------------------------------------------

# My answer: ...