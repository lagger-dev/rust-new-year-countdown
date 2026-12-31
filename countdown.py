from datetime import datetime, timezone

now = datetime.now(timezone.utc)
next_year = now.year + 1
new_year = datetime(next_year, 1, 1, tzinfo=timezone.utc)
remaining = new_year - now

days = remaining.days
hours, seconds = divmod(remaining.seconds, 3600)
minutes, seconds = divmod(seconds, 60)

print(f"Now: {now.strftime('%Y-%m-%d %H:%M:%S UTC')}")
print(f"Next New Year: {next_year}-01-01 00:00:00 UTC")
print(f"Remaining: {days}d {hours}h {minutes}m {seconds}s")
