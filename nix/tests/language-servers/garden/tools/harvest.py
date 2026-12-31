def weigh(crop: str, crates: int, kilos: float) -> str:
    return f"{crop}: {crates * kilos} kg"


print(weigh("Beans", 4, 7.5))
