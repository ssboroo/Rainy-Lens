"""Track daily accepted automatic entries in Ulaanbaatar local time."""
import argparse
import datetime
import json
import pathlib
from zoneinfo import ZoneInfo

DAILY_LIMIT = 10_000

def read(path, day):
    if not path.exists():
        return 0
    state = json.loads(path.read_text(encoding="utf-8"))
    saved_day = datetime.date.fromisoformat(state["day"])
    current = datetime.date.fromisoformat(day)
    used = state["used"]
    if type(used) is not int or not 0 <= used <= DAILY_LIMIT:
        raise ValueError("Invalid daily budget")
    if saved_day > current:
        raise ValueError("Daily budget is from the future")
    return used if saved_day == current else 0

def advance(path, day, added):
    used = read(path, day)
    if not 0 <= added <= DAILY_LIMIT-used:
        raise ValueError("Daily budget exceeded")
    path.write_text(json.dumps({"day":day,"used":used+added}, indent=2)+"\n", encoding="utf-8")
    return used+added

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--state",type=pathlib.Path,required=True)
    p.add_argument("--day",default=datetime.datetime.now(ZoneInfo("Asia/Ulaanbaatar")).date().isoformat())
    p.add_argument("--add",type=int)
    a=p.parse_args()
    used=read(a.state,a.day) if a.add is None else advance(a.state,a.day,a.add)
    print(json.dumps({"day":a.day,"used":used,"remaining":DAILY_LIMIT-used,"limit":DAILY_LIMIT}))

if __name__=="__main__":
    main()
