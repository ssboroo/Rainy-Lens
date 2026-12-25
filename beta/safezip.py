"""Extract zip archives without writing outside the destination directory."""
from pathlib import Path
from zipfile import ZipFile


def safe_extract(archive, destination):
    destination = Path(destination).resolve()
    destination.mkdir(parents=True, exist_ok=True)
    with ZipFile(archive) as bundle:
        for info in bundle.infolist():
            target = (destination / info.filename).resolve()
            if target != destination and destination not in target.parents:
                raise ValueError(f"Unsafe archive path: {info.filename}")
        bundle.extractall(destination)
