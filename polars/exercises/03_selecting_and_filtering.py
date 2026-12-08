"""
Exercise 03 — Selecting columns and filtering rows
==================================================

Concepts:
    - select / with_columns and pl.col expressions
    - boolean filters: ==, &, |, ~, is_in
    - computing new columns (revenue = quantity * unit_price)

Requires the data from exercise 02 (run generate_data.py if needed).
"""

from pathlib import Path

import polars as pl

DATA_DIR = Path(__file__).resolve().parent.parent / "data"
df_sales = pl.read_csv(DATA_DIR / "sales.csv")

# ---------------------------------------------------------------------
# TODO 1 — Create `df` = df_sales keeping ONLY these columns:
#          order_id, date, region, channel, quantity, unit_price.
#          Hint: .select("order_id", "date", ...) or pl.col(...)
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — Add a computed column `revenue` = quantity * unit_price
#          WITHOUT dropping the existing columns.
#          (This one hint is given on purpose — read it, type it, run it:)
#              .with_columns(revenue=pl.col("quantity") * pl.col("unit_price"))
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Filter `df` down to orders from the "North" region only.
#          Print .shape before and after. How many rows survived?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — Now filter for: region == "South" AND quantity >= 5.
#          Hint: combine two conditions with & and wrap EACH condition
#          in its own parentheses.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — Two filters to try:
#          a) channel == "Online" AND unit_price > 100
#          b) region is one of ["North", "East"]  -> use .is_in([...])
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 6 — Negation practice: keep only rows where region is NOT "West".
#          Hint: the ~ operator in front of a condition.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): why do conditions need parentheses
# around each part when combined with &? What does Python actually do
# with `a == 1 & b == 2`? (Hint: operator precedence.)
# ---------------------------------------------------------------------

# My answer: ...