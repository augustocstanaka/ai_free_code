"""
Exercise 08 — Strings, dates & your first mini-project
======================================================

Concepts:
    - string methods: .str.to_uppercase(), .str.contains(...)
    - date parts: .dt.month(), .dt.weekday()
    - MINI PROJECT: combine everything into one report

Load sales.csv + products.csv and join them (exercise 06 skills).
"""

from pathlib import Path

import polars as pl

DATA_DIR = Path(__file__).resolve().parent.parent / "data"
df_sales = pl.read_csv(DATA_DIR / "sales.csv")
df_products = pl.read_csv(DATA_DIR / "products.csv")

# ---------------------------------------------------------------------
# TODO 0 — Join sales with products (you'll reuse this all exercise),
#          and add `revenue` and `profit` columns like in exercise 06.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 1 — Strings: add a column `product_upper` = product_name in
#          uppercase. Then filter to rows where the name contains
#          "coffee" CASE-INSENSITIVELY.
#          Note: .str.contains() has no case flag in this Polars version,
#          so lowercase BOTH sides before comparing. Figure out how.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — Dates: add `month` and `weekday` columns from `date`.
#          Hint: pl.col("date").dt.month() / .dt.weekday()
#          Then answer: which weekday has the most orders?
#          (group_by + count)
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Filter to Q1 2024 only (months 1-3). How many rows, and what
#          is total revenue for the quarter?
#          Hint: .is_between(1, 3) on your month column.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# MINI PROJECT — Build a one-shot report DataFrame with:
#   * one row per (region, category)
#   * columns: total_revenue, total_profit, n_orders
#   * sorted by total_profit descending
# Print it. Then save it with .write_csv(DATA_DIR / "report.csv") and
# open the file in VS Code to verify it looks right.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): look at your report — which region +
# category combo is most profitable? Does that match your intuition, or
# did the random data surprise you? Why might synthetic data do that?
# ---------------------------------------------------------------------

# My answer: ...