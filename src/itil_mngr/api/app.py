"""The FastAPI application; `scripts/run-server.sh` serves it."""

from fastapi import FastAPI

app = FastAPI(title="itil-mngr")


@app.get("/health")
def health() -> dict[str, str]:
    """Liveness probe: answers while the process serves requests."""
    return {"status": "ok"}
