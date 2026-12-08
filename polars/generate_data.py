"""
Generate the synthetic datasets used by the Polars exercises.

Run once from the repo root:

    uv run python polars/generate_data.py

This creates:
    polars/data/sales.csv     (~600 orders, year 2024)
    polars/data/products.csv  (20 products)

You don't need to understand every line — it's just setup infrastructure.
Feel free to tweak the seed or row counts and re-run for fresh data.
"""

import random
from datetime import date, timedelta
from pathlib import Path

import polars as pl

random.seed(42)  # fixed seed -> same data every time

DATA_DIR = Path(__file__).resolve().parent / "data"
DATA_DIR.mkdir(exist_ok=True)

# --- products -----------------------------------------------------------

CATEGORIES = {
    "Electronics": [
        "Wireless Mouse",
        "Mechanical Keyboard",
        "USB-C Hub",
        "Webcam",
        "Noise-Cancel Headphones",
    ],
    "Clothing": [
        "Cotton T-Shirt",
        "Hoodie",
        "Running Shorts",
        "Wool Socks",
        "Denim Jacket",
    ],
    "Home": [
        "Desk Lamp",
        "Coffee Grinder",
        "Throw Pillow",
        "Cutting Board",
        "Storage Boxes",
    ],
    "Food": [
        "Green Tea",
        "Dark Chocolate",
        "Olive Oil",
        "Granola Bars",
        "Instant Coffee",
    ],
}

products = []
pid = 0
for category, names in CATEGORIES.items():
    for name in names:
        pid += 1
        products.append(
            {
                "product_id": f"P{pid:02d}",
                "product_name": name,
                "category": category,
                "cost": round(random.uniform(2.0, 60.0), 2),
            }
        )

pl.DataFrame(products).write_csv(DATA_DIR / "products.csv")

# --- sales --------------------------------------------------------------

REGIONS = ["North", "South", "East", "West"]
CHANNELS = ["Online", "Retail"]
N_ORDERS = 600
START = date(2024, 1, 1)

sales = []
for i in range(1, N_ORDERS + 1):
    product = random.choice(products)
    unit_price = round(product["cost"] * random.uniform(1.5, 3.0), 2)
    sales.append(
        {
            "order_id": f"O{i:04d}",
            "date": START + timedelta(days=random.randint(0, 365)),
            "customer_id": f"C{random.randint(1, 80):03d}",
            "product_id": product["product_id"],
            "region": random.choice(REGIONS),
            "channel": random.choice(CHANNELS),
            "quantity": random.randint(1, 10),
            "unit_price": unit_price,
        }
    )

pl.DataFrame(sales).write_csv(DATA_DIR / "sales.csv")

print(f"Wrote {len(products)} products and {len(sales)} sales rows to {DATA_DIR}")