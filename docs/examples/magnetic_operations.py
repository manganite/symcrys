"""The operations of the magnetic point group -3'm', each by its Seitz symbol and by its text form:
the image of the point x,y,z and that of the magnetic moment [u,v,w]."""

from symcrys.magnetic_point_groups import MagneticPointGroup

setting = MagneticPointGroup("-3'm'").standard_setting()
print(setting)
operations = setting.operations()
for operation, description in zip(operations, setting.describe_operations(), strict=True):
    print(f"  {description}: {operation}")
print(f"with time reversal: {sum(op.has_time_reversal() for op in operations)}")
