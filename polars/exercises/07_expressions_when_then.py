"""
Exercise 07 — Expressions and when/then/otherwise
=================================================

Concepts:
    - pl.when(...).then(...).otherwise(...) as an EXPRESSION
    - chaining .when() for multiple branches (like elif)
    - building readable multi-step pipelines

Load sales.csv and add `revenue` like in exercise 05.
"""

from pathlib import Path

import polars as pl

DATA_DIR = Path(__file__).resolve().parent.parent / "data"
df_sales = pl.read_csv(DATA_DIR / "sales.csv").with_columns(
    revenue=pl.col("quantity") * pl.col("unit_price")
)

# ---------------------------------------------------------------------
# TODO 1 — Add an `order_size` column:
#              quantity <= 3   -> "Small"
#              quantity <= 7   -> "Medium"
#              otherwise       -> "Large"
#          Hint (structure only — type it yourself):
#              pl.when(pl.col("quantity") <= 3)
#                .then("Small")
#                .when(pl.col("quantity") <= 7)
#                .then("Medium")
#                .otherwise("Large")
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — Add a `discount` column: orders with revenue > 500 get 10%
#          off, revenue between 200 and 500 get 5%, everyone else 0.
#          Then add `final_revenue` = revenue * (1 - discount), rounded
#          to 2 decimals (.round(2)).
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Count orders per order_size ("Small"/"Medium"/"Large") using
#          group_by + agg. Which size is most common?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — One-liner practice: in a SINGLE .select(...) produce:
#          order_id, final_revenue rounded to 2 decimals, and a boolean
#          `is_big` that is True when final_revenue > 400.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — Stretch (window functions): add a column `share_of_region`
#          = revenue / total revenue of that order's region.
#          Hint: pl.col("revenue") / pl.col("revenue").sum().over("region")
#          Look up ".over" in the docs if the hint isn't enough.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): why is when/then an EXPRESSION rather
# than a Python if/else? What would happen if you tried
# `if pl.col("quantity") > 3:` in plain Python?
# ---------------------------------------------------------------------

# My answer: ...