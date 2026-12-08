"""
Exercise 02 — Reading real files (and meeting the lazy API)
===========================================================

Concepts:
    - pl.read_csv: load a CSV eagerly into a DataFrame
    - schema / dtypes / describe: getting to know a dataset
    - pl.scan_csv: the LAZY alternative (preview only for now)

Before starting, generate the data (once, from the repo root):

    uv run python polars/generate_data.py
"""

from pathlib import Path

import polars as pl

# Data lives in polars/data/. This line makes the path work no matter
# where you run the file from — type it, then figure out what it does:
DATA_DIR = Path(__file__).resolve().parent.parent / "data"

# ---------------------------------------------------------------------
# TODO 1 — Load `sales.csv` into a variable called `df_sales`.
#          Hint: pl.read_csv(...)
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 2 — Print the shape, columns and dtypes of df_sales.
#          How many rows? Which dtype is `date`?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Show a few rows with .head(). Does the date column look
#          like real dates or like plain strings?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — Summarise ONLY the numeric columns (quantity, unit_price).
#          Hint: .select("quantity", "unit_price") then .describe()
#          Read one stat out loud to yourself, e.g. "the mean unit
#          price is about ...".
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — Also load `products.csv` into `df_products` (you'll need it
#          in exercise 06). Print its shape.
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 6 — Try the lazy version:
#              lf = pl.scan_csv(DATA_DIR / "sales.csv")
#          Print lf.collect_schema() — notice NOTHING was loaded into
#          memory yet. Then call .collect() and compare the result with
#          df_sales from TODO 1. Are they identical?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (answer as a comment): when would you prefer scan_csv over
# read_csv? What happens to your memory on a 50 GB file?
# ---------------------------------------------------------------------

# My answer: ...