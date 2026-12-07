import importlib.util
import os

import pytest
from hypothesis import settings

import rapidquery as rq
from rapidquery._core import _feature_only_stdlib_json

USING_ORJSON = importlib.util.find_spec("orjson") is not None and not _feature_only_stdlib_json

settings.register_profile("default", max_examples=50, deadline=None)
settings.register_profile("slow", max_examples=500, deadline=None)
settings.load_profile(os.environ.get("HYPOTHESIS_PROFILE", "default"))


ALL_DIALECTS: list[rq.dialects.Dialect] = [
    rq.dialects.DuckDB(),
    rq.dialects.MsSQL(),
    rq.dialects.MySQL(),
    rq.dialects.Oracle(),
    rq.dialects.PostgreSQL(),
    rq.dialects.SQLite(),
]


@pytest.fixture(params=ALL_DIALECTS)
def dialect(request: pytest.FixtureRequest) -> rq.dialects.Dialect:
    """Every builtin Dialects."""
    return request.param
