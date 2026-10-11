from fastapi.testclient import TestClient

from itil_mngr.api.app import app


def test_health_answers_ok_while_the_server_runs() -> None:
    response = TestClient(app).get("/health")

    assert response.status_code == 200
    assert response.json() == {"status": "ok"}
