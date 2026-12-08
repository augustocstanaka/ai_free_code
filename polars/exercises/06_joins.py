"""
Exercise 06 — Joins
===================

Concepts:
    - joining sales with products on product_id
    - inner vs left vs semi/anti joins
    - computing profit once you have cost data

Load both CSVs (sales + products) at the top, like exercise 02 taught you.
"""

from pathlib import Path

import polars as pl

DATA_DIR = Path(__file__).resolve().parent.parent / "data"
df_sales = pl.read_csv(DATA_DIR / "sales.csv")
df_products = pl.read_csv(DATA_DIR / "products.csv")

# ---------------------------------------------------------------------
# TODO 1 — Join df_sales with df_products on product_id (the default is
#          an inner join). Print the shape before and after — did the
#          row count change? Why / why not?
#          Hint: .join(df_products, on="product_id")
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — After joining, add TWO computed columns in one call:
#              revenue = quantity * unit_price
#              profit  = revenue - quantity * cost
#          Hint: .with_columns(revenue=..., profit=...)
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Which category earns the most total profit?
#          group_by("category") + sum of profit, sorted descending.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — Experiment with other join types: "left", "semi" and "anti".
#          semi/anti return columns from the LEFT table only (no product
#          columns get added). For each one, write a comment saying what
#          question it answers about the data.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — Sanity check: are there any sales rows whose product_id is
#          NOT in products.csv? Hint: anti join, then check .shape.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): if the right table had TWO rows with
# the same product_id, what would happen to the joined row count?
# Try it on a tiny example in scratch/playground.py if you like.
# ---------------------------------------------------------------------

# My answer: ...