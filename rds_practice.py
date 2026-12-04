# ============================================================
# RDS EXPLORATION PRACTICE
# Fill in each step below. Keep code under the matching comment.
# Libraries already installed: pyreadr, rdata, pandas
# ============================================================

import warnings

print("Starting RDS exploration practice...")

dir(warnings)  # Check available functions in warnings module

# how to do a thing here
import pandas as pd

pd.read_csv()

# ------------------------------------------------------------
# 1. IMPORTS
# Import pandas as pd
# Import pyreadr (which reads .rds and .rda files)
# Import rdata (alternative reader for R data files)
# Import warnings and ignore UserWarning noise from rdata
# ------------------------------------------------------------

import pyreadr

# ------------------------------------------------------------
# 2. SET THE FILE PATH
# Create a variable rds_path pointing to your .rds file
# Tip: use a raw string r"..." on Windows paths
# ------------------------------------------------------------


# ------------------------------------------------------------
# 3. LOAD THE FILE (try both methods)
# Method A: pyreadr.read_r(rds_path) -> returns a dict-like object
# Method B: rdata.read_rds(rds_path) -> returns an object with .variables
# ------------------------------------------------------------


# ------------------------------------------------------------
# 4. GET THE DATAFRAME OUT
# For pyreadr: grab the first (or named) value from the result
# For rdata: access the "variables" attribute
# Print type(df) to confirm it is a pandas DataFrame
# ------------------------------------------------------------


# ------------------------------------------------------------
# 5. BASIC SHAPE AND INFO
# Print df.shape (rows, columns)
# Print df.columns (column names)
# Print df.dtypes (column types)
# Print df.info() (non-null counts and memory)
# ------------------------------------------------------------


# ------------------------------------------------------------
# 6. PEEK AT THE DATA
# Print df.head() (first 5 rows)
# Print df.tail() (last 5 rows)
# Print df.sample(5) (random rows)
# ------------------------------------------------------------


# ------------------------------------------------------------
# 7. COLUMN OVERVIEW
# Print df.describe() for numeric summary
# Print df.describe(include="all") for everything
# Loop over df.columns and print each name + dtype
# ------------------------------------------------------------


# ------------------------------------------------------------
# 8. MISSING VALUES
# Print df.isna().sum() (missing per column)
# Sort it descending to see the worst columns first
# ------------------------------------------------------------


# ------------------------------------------------------------
# 9. VALUE COUNTS (categorical columns)
# Pick a column and use df["col"].value_counts()
# Try value_counts(dropna=False) to include missing values
# ------------------------------------------------------------


# ------------------------------------------------------------
# 10. FILTERING
# Select rows where a numeric column is above its mean
# Select rows where a categorical column equals some value
# Combine two conditions with & (wrap each in parentheses)
# ------------------------------------------------------------


# ------------------------------------------------------------
# 11. SELECTING COLUMNS
# Select one column: df["col"]
# Select several: df[["col1", "col2"]]
# Select with .loc for rows + columns together
# ------------------------------------------------------------


# ------------------------------------------------------------
# 12. GROUPING AND AGGREGATION
# Group by a categorical column: df.groupby("col")
# Aggregate a numeric column with .mean(), .sum(), .count()
# Try .agg(["mean", "min", "max"])
# ------------------------------------------------------------


# ------------------------------------------------------------
# 13. SORTING
# Sort by one column: df.sort_values("col")
# Sort by several: df.sort_values(["col1", "col2"])
# Use ascending=False for descending order
# ------------------------------------------------------------


# ------------------------------------------------------------
# 14. NEW COLUMNS
# Create a column from an existing one (e.g. a ratio)
# Use .str methods for text and pd.to_numeric() for numbers
# ------------------------------------------------------------


# ------------------------------------------------------------
# 15. SAVE YOUR WORK (optional)
# Save to CSV: df.to_csv("out.csv", index=False)
# Save to Excel: df.to_excel("out.xlsx", index=False)
# ------------------------------------------------------------


# ------------------------------------------------------------
# 16. REFLECT
# Which reader worked best (pyreadr or rdata)?
# Any columns that loaded as the wrong type?
# What would you check next in this dataset?
# ------------------------------------------------------------
