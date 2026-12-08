"""
Exercise 05 — Grouping and aggregating
======================================

Concepts:
    - group_by(...).agg(...)
    - multiple aggregations at once, named with aliases
    - grouping by two keys, filtering after aggregation

Load sales.csv first and add the `revenue` column from exercise 03.
"""

from pathlib import Path

import polars as pl

DATA_DIR = Path(__file__).resolve().parent.parent / "data"
df_sales = pl.read_csv(DATA_DIR / "sales.csv").with_columns(
    revenue=pl.col("quantity") * pl.col("unit_price")
)

# ---------------------------------------------------------------------
# TODO 1 — Total revenue per region.
#          Hint: .group_by("region").agg(pl.col("revenue").sum())
#          Then sort the result so the biggest region is on top.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — Same grouping, but THREE stats at once:
#          total revenue (sum), number of orders (.len()), and average
#          quantity (.mean()). Give each a clear name with .alias("...")
#          or keyword arguments inside agg().
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Group by TWO keys: region AND channel. Which combination
#          earns the most total revenue?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — Average unit_price per product_id, then keep only products
#          whose average is above 100.
#          Hint: .filter(...) works on the aggregated result too —
#          chain it after group_by().agg().
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — Count how many orders each customer made and show the top 3
#          customers by order count. (sort + head again!)
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): what's the difference between .count()
# and .len() inside an agg? When would they give different answers?
# ---------------------------------------------------------------------

# My answer: ...