import warnings

import rdata

warnings.filterwarnings("ignore", category=UserWarning)

rds_path = "/mnt/c/users/augusto.tanaka/code/dip_ipardes/pad_lean/data/processed/morador_calib2_ANON.rds"
print(rds_path)

converted = rdata.read_rds(rds_path)
df = converted["variables"]

print(df.shape)
print(df.head())
