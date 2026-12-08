"""
Exercise 01 — Your first Polars DataFrame
=========================================

Concepts:
    - building a DataFrame from a dictionary of lists
    - inspecting it: shape, columns, dtypes, head/tail
    - the difference between df["col"] and df.select("col")

Rules of this track:
    1. Read each TODO, then TYPE the code yourself below it (no copy-paste).
    2. Run the file after each task and check the output:
           uv run python polars/exercises/01_first_dataframe.py
       (from the repo root — or just press F5 in VS Code)
    3. Only move on when your code runs AND the result makes sense to you.

Docs: https://docs.pola.rs/api-reference/stable/dataframe/
"""

import polars as pl

# ---------------------------------------------------------------------
# TODO 1 — Build a DataFrame called `df` from these three lists:
#              names = ["Ana", "Bruno", "Carla"]
#              ages  = [34, 28, 41]
#              city  = ["Lisbon", "Porto", "Lisbon"]
#          Hint: pl.DataFrame(...) accepts a dict of lists.
# ---------------------------------------------------------------------


# (type your code here)


# ---------------------------------------------------------------------
# TODO 2 — Print df.shape. Is it a method or an attribute?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 3 — Print df.columns and df.dtypes. What dtype did Polars pick
#          for `ages`, and why do you think that is?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 4 — Show the first 2 rows, then only the last row.
#          Hint: .head(2) and .tail(1)
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# TODO 5 — Get the `ages` column two ways and compare what comes back:
#              a) df["ages"]
#              b) df.select("ages")
#          Print both. What's different about their types?
# ---------------------------------------------------------------------


# ---------------------------------------------------------------------
# THINKING (write your answer as a comment):
# Polars is "eager" by default — expressions run the moment you call them.
# In exercise 02 you'll meet pl.scan_csv, the lazy alternative.
# In your own words: what do you think "lazy evaluation" means?
# ---------------------------------------------------------------------

# My answer: ...