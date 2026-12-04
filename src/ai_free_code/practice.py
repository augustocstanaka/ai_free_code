"""Practice exercises — fill in each TODO yourself, guided by the comments.

Run with:  uv run python -m ai_free_code.practice
"""

# ---------------------------------------------------------------------------
# Exercise 1: pandas basics
# ---------------------------------------------------------------------------
# Goal: create a small DataFrame from a dict of lists, then inspect it.
# Hints:
#   - import pandas as pd
#   - pd.DataFrame({...}) takes {column_name: [values]}
#   - use .shape and .head() to inspect

import pandas as pd  # TODO: is this the right import? fix if not


def exercise_1():
    data = {
        "name": ["ana", "bruno", "carla"],
        "age": [23, 41, 35],
        "city": ["SP", "RJ", "MG"],
    }
    # TODO: create a DataFrame from `data` and assign it to `df`
    df = None

    # TODO: print the shape of df (rows, columns)
    pass

    # TODO: print only the first 2 rows
    pass


# ---------------------------------------------------------------------------
# Exercise 2: filtering and selecting columns
# ---------------------------------------------------------------------------
# Goal: filter rows where age > 30, then select only name + city.
# Hints:
#   - boolean mask: df[df["age"] > 30]
#   - column selection: df[["col1", "col2"]]


def exercise_2(df):
    # TODO: filter rows where age is greater than 30 -> `older`
    older = None

    # TODO: from `older`, keep only the "name" and "city" columns -> `result`
    result = None

    return result


# ---------------------------------------------------------------------------
# Exercise 3: adding a computed column
# ---------------------------------------------------------------------------
# Goal: add a new column "decade_born" estimated as 2026 - age.
# Hints:
#   - df["new_col"] = expression using existing columns


def exercise_3(df):
    # TODO: create column "decade_born" = 2026 minus age
    pass

    return df


# ---------------------------------------------------------------------------
# Exercise 4: groupby + aggregate
# ---------------------------------------------------------------------------
# Goal: average age per city.
# Hints:
#   - df.groupby("city")["age"].mean()


def exercise_4(df):
    # TODO: compute the mean age grouped by city -> `avg_age_by_city`
    avg_age_by_city = None

    return avg_age_by_city


# ---------------------------------------------------------------------------
# Exercise 5: read an RDS file (optional, needs a real .rds path)
# ---------------------------------------------------------------------------
# Goal: load an .rds file with rdata and turn it into a DataFrame.
# Hints:
#   - import rdata
#   - converted = rdata.read_rds(path)  -> dict-like
#   - df = converted["variables"]


def exercise_5(rds_path):
    # TODO: read the RDS file and return a DataFrame
    pass


# ---------------------------------------------------------------------------
# Runner — don't modify, just run it once your exercises are done.
# ---------------------------------------------------------------------------

if __name__ == "__main__":
    df = None  # will be set by exercise_1 if you wire it up

    print("=== Exercise 1 ===")
    exercise_1()

    print("\n=== Exercise 2 ===")
    # TODO: build a sample df here (reuse exercise_1's data) and pass it in
    # result = exercise_2(df)
    # print(result)

    print("\n=== Exercise 3 ===")
    # out = exercise_3(df.copy())
    # print(out)

    print("\n=== Exercise 4 ===")
    # print(exercise_4(df))