import datetime
import decimal
import json
import typing
import uuid
from dataclasses import dataclass

import hypothesis
import pytest
from hypothesis import strategies as st

from rapidquery import dialects, serializers

from .conftest import USING_ORJSON

_NOT_INT_STRATEGIES = st.one_of(st.floats(allow_nan=False), st.text(), st.none(), st.binary())
_NOT_STR_STRATEGIES = st.one_of(st.integers(), st.none(), st.binary())
_NOT_BYTES_STRATEGIES = st.one_of(st.text(), st.integers(), st.none(), st.binary().map(bytearray))
_PRINTABLE_KEY_STRATEGIES = st.text(alphabet=st.characters(min_codepoint=32, max_codepoint=126), min_size=1)


@dataclass(frozen=True, slots=True)
class ExampleDataclass:
    x: int


class TestIntegerSerializer:
    def test_values_and_dialects(self, dialect: dialects.Dialect):
        serializer = serializers.IntegerSerializer()
        assert serializer.serialize(dialect, 1) == "1"
        assert serializer.serialize(dialect, 18_446_744_073_709_551_615) == "18446744073709551615"
        assert serializer.serialize(dialect, -9_223_372_036_854_775_808) == "-9223372036854775808"
        assert serializer.serialize(dialect, True) == "1"
        assert serializer.serialize(dialect, False) == "0"

    @hypothesis.given(st.integers(min_value=-(10**30), max_value=10**30))
    def test_integers_match_str(self, value: int):
        assert serializers.IntegerSerializer().serialize(dialects.PostgreSQL(), value) == str(value)

    @hypothesis.given(st.booleans())
    def test_bools_are_digits(self, value: bool):
        assert serializers.IntegerSerializer().serialize(dialects.PostgreSQL(), value) == ("1" if value else "0")

    @hypothesis.given(_NOT_INT_STRATEGIES)
    def test_rejects_non_int(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.IntegerSerializer().serialize(dialects.PostgreSQL(), value)


class TestFloatSerializer:
    def test_values_and_dialects(self, dialect: dialects.Dialect):
        serializer = serializers.FloatSerializer()
        assert serializer.serialize(dialect, 1.1) == "1.1"
        assert serializer.serialize(dialect, 1) == "1"
        assert serializer.serialize(dialect, 1.0) == "1.0"
        assert serializer.serialize(dialect, decimal.Decimal("1.3435")) == "1.3435"

    @hypothesis.given(st.floats(allow_nan=False, allow_infinity=False))
    def test_finite_floats_render(self, value: float):
        text = serializers.FloatSerializer().serialize(dialects.PostgreSQL(), value)
        assert "nan" not in text.lower()
        assert "inf" not in text.lower()

    @hypothesis.given(st.sampled_from([float("nan"), float("inf"), float("-inf")]))
    def test_rejects_non_finite(self, value: float):
        with pytest.raises(ValueError):
            serializers.FloatSerializer().serialize(dialects.PostgreSQL(), value)

    @hypothesis.given(st.integers(min_value=-(10**20), max_value=10**20))
    def test_integers_match_str(self, value: int):
        assert serializers.FloatSerializer().serialize(dialects.PostgreSQL(), value) == str(value)

    @hypothesis.given(st.decimals(min_value=-(10**20), max_value=10**20, allow_nan=False, allow_infinity=False))
    def test_decimals_match_str(self, value: decimal.Decimal):
        assert serializers.FloatSerializer().serialize(dialects.PostgreSQL(), value) == str(value)

    @hypothesis.given(st.text())
    def test_rejects_non_numeric(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.FloatSerializer().serialize(dialects.PostgreSQL(), value)


class TestBooleanSerializer:
    def test_values_and_dialects(self, dialect: dialects.Dialect):
        serializer = serializers.BooleanSerializer()
        assert serializer.serialize(dialect, True) in ("1", "TRUE")
        assert serializer.serialize(dialect, False) in ("0", "FALSE")

    @hypothesis.given(st.one_of(st.integers(), st.text()))
    def test_rejects_non_bool(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.BooleanSerializer().serialize(dialects.PostgreSQL(), value)


# (dialect, value, sql).
_STRING_CASES: list[tuple[dialects.Dialect, str, str]] = [
    # '{single}'
    (dialects.Oracle(), "hello", "'hello'"),
    (dialects.Oracle(), "O'Brien", "'O''Brien'"),
    (dialects.Oracle(), "a\\b", r"'a\b'"),
    (dialects.SQLite(), "a\nb", "'a\nb'"),
    (dialects.SQLite(), 'say "hi"', "'say \"hi\"'"),
    (dialects.SQLite(), "\t", "'\t'"),
    # N'{single}'
    (dialects.MsSQL(), "\x01", "N'\x01'"),
    (dialects.MsSQL(), "\x1a", "N'\x1a'"),
    # E'{hex}'
    (dialects.PostgreSQL(), "hello", "E'hello'"),
    (dialects.PostgreSQL(), "O'Brien", r"E'O\'Brien'"),
    (dialects.PostgreSQL(), "a\\b", r"E'a\\b'"),
    (dialects.PostgreSQL(), "a\nb", r"E'a\nb'"),
    (dialects.PostgreSQL(), 'say "hi"', "E'say \"hi\"'"),
    (dialects.DuckDB(), "\t", r"E'\t'"),
    (dialects.DuckDB(), "\x01", r"E'\x01'"),
    (dialects.DuckDB(), "\x1a", r"E'\x1A'"),
    # MySQL doesn't use template
    (dialects.MySQL(), "hello", "'hello'"),
    (dialects.MySQL(), "O'Brien", r"'O\'Brien'"),
    (dialects.MySQL(), "a\\b", r"'a\\b'"),
    (dialects.MySQL(), "a\nb", r"'a\nb'"),
    (dialects.MySQL(), 'say "hi"', r"'say \"hi\"'"),
    (dialects.MySQL(), "\t", "'\t'"),
    (dialects.MySQL(), "\x01", "'\x01'"),
    (dialects.MySQL(), "\x1a", r"'\Z'"),
]


class TestStringSerializer:
    def test_values_and_dialects(self, dialect: dialects.Dialect):
        serializer = serializers.StringSerializer()
        serializer.serialize(dialect, "Hello World")

    @pytest.mark.parametrize(("d", "value", "expected"), _STRING_CASES)
    def test_escape_key(self, d: dialects.Dialect, value: str, expected: str):
        assert serializers.StringSerializer().serialize(d, value) == expected

    @hypothesis.given(st.text())
    def test_single_quotes_round_trip(self, value: str):
        rendered = serializers.StringSerializer().serialize(dialects.SQLite(), value)
        assert rendered[0] == rendered[-1] == "'"
        assert rendered[1:-1].replace("''", "'") == value

    @hypothesis.given(st.text(), st.text())
    def test_not_reject_nul(self, left: str, right: str):
        serializers.StringSerializer().serialize(dialects.SQLite(), left + "\0" + right)

    @hypothesis.given(_NOT_STR_STRATEGIES)
    def test_rejects_non_str(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.StringSerializer().serialize(dialects.PostgreSQL(), value)


class TestUuidSerializer:
    def test_values_and_dialects(self, dialect: dialects.Dialect):
        serializer = serializers.UuidSerializer()
        val = uuid.uuid4()
        include = str(val)

        try:
            assert include in serializer.serialize(dialect, val.hex)
            assert include in serializer.serialize(dialect, val.urn)
            assert include in serializer.serialize(dialect, str(val))
            assert include in serializer.serialize(dialect, val)
        except NotImplementedError:
            # dialect does not support it
            pass

    @hypothesis.given(st.uuids())
    def test_uuids_match_str(self, value: uuid.UUID):
        assert str(value) in serializers.UuidSerializer().serialize(dialects.PostgreSQL(), value)

    @hypothesis.given(st.uuids())
    def test_unsupported(self, value: uuid.UUID):
        with pytest.raises(NotImplementedError, match="UUID literal"):
            serializers.UuidSerializer().serialize(dialects.Oracle(), value)

    @hypothesis.given(st.text(alphabet="xyz", min_size=1))
    def test_invalid_str(self, value: str):
        with pytest.raises(ValueError):
            serializers.UuidSerializer().serialize(dialects.PostgreSQL(), value)

    @hypothesis.given(st.integers())
    def test_rejects_non_uuid(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.UuidSerializer().serialize(dialects.PostgreSQL(), value)


class TestBytesSerializer:
    @pytest.mark.parametrize(
        ("d", "dead", "empty"),
        [
            (dialects.DuckDB(), "X'DEAD'", "X''"),
            (dialects.MsSQL(), "0xDEAD", "0x"),
            (dialects.MySQL(), "X'DEAD'", "X''"),
            (dialects.Oracle(), "HEXTORAW('DEAD')", "HEXTORAW('')"),
            (dialects.PostgreSQL(), r"'\xDEAD'", r"'\x'"),
            (dialects.SQLite(), "X'DEAD'", "X''"),
        ],
    )
    def test_bytes_template(self, d: dialects.Dialect, dead: str, empty: str):
        serializer = serializers.BytesSerializer()
        assert serializer.serialize(d, b"\xde\xad") == dead
        assert serializer.serialize(d, b"") == empty

    @hypothesis.given(st.binary())
    def test_bytes_are_uppercase_hex(self, value: bytes):
        assert serializers.BytesSerializer().serialize(dialects.DuckDB(), value) == "X'" + value.hex().upper() + "'"

    @hypothesis.given(_NOT_BYTES_STRATEGIES)
    def test_bytes_rejects_non_exact_bytes(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.BytesSerializer().serialize(dialects.DuckDB(), value)


class TestBitSerializer:
    @pytest.mark.parametrize(
        ("d", "num", "expected"),
        [
            (dialects.DuckDB(), 2, "B'10'"),
            (dialects.MsSQL(), 0, "0"),
            (dialects.MsSQL(), 1, "1"),
            (dialects.MySQL(), 5, "0b101"),
            (dialects.PostgreSQL(), 5, "B'101'"),
        ],
    )
    def test_values_and_dialects(self, d: dialects.Dialect, num: int, expected: str):
        assert serializers.BitSerializer().serialize(d, num) == expected

    def test_unsupported(self):
        with pytest.raises(NotImplementedError):
            serializers.BitSerializer().serialize(dialects.Oracle(), 1)

        # MsSQL only supports 1 and 0 for bits
        with pytest.raises(NotImplementedError):
            serializers.BitSerializer().serialize(dialects.MsSQL(), 2)


# (dialect, value, sql).
_JSON_CASES: list[tuple[dialects.Dialect, typing.Any, str]] = [
    # '{single}'
    (dialects.Oracle(), 10, "'10'"),
    (dialects.SQLite(), "10", "'\"10\"'"),
    # N'{single}'
    (dialects.MsSQL(), {"a": 1}, "N'{\"a\":1}'"),
]


class TestJsonSerializer:
    @pytest.mark.parametrize(("d", "value", "expected"), _JSON_CASES)
    def test_dumps_then_wraps(self, d: dialects.Dialect, value: typing.Any, expected: str):
        assert serializers.JsonSerializer().serialize(d, value) == expected

    @hypothesis.given(st.dictionaries(_PRINTABLE_KEY_STRATEGIES, st.integers(), max_size=5))
    def test_printable_objects_match_compact_json(self, value: dict[str, int]):
        dumped = json.dumps(value, separators=(",", ":"), ensure_ascii=True).replace("'", "''")
        assert serializers.JsonSerializer().serialize(dialects.SQLite(), value) == f"'{dumped}'"

    def test_orjson_only_values(self):
        serializer = serializers.JsonSerializer()
        extras = [
            (
                datetime.datetime(2024, 10, 1, tzinfo=datetime.timezone.utc),
                "E'\"2024-10-01T00:00:00+00:00\"'",
            ),
            (uuid.UUID("09ef80c7-452a-4910-bc70-4c7916c70964"), f"E'\"09ef80c7-452a-4910-bc70-4c7916c70964\"'"),
            (ExampleDataclass(x=1), "E'{\"x\":1}'"),
        ]
        for obj, expected in extras:
            if USING_ORJSON:
                assert serializer.serialize(dialects.PostgreSQL(), obj) == expected
            else:
                with pytest.raises(TypeError):
                    serializer.serialize(dialects.PostgreSQL(), obj)


class TestDateSerializers:
    @pytest.mark.parametrize(
        ("d", "expected"),
        [
            (dialects.DuckDB(), "DATE E'2024-01-15'"),
            (dialects.MsSQL(), "N'2024-01-15'"),
            (dialects.MySQL(), "'2024-01-15'"),
            (dialects.Oracle(), "'2024-01-15'"),
            (dialects.PostgreSQL(), "E'2024-01-15'"),
            (dialects.SQLite(), "'2024-01-15'"),
        ],
    )
    def test_date(self, d: dialects.Dialect, expected: str):
        assert serializers.DateSerializer().serialize(d, datetime.date(2024, 1, 15)) == expected

    @hypothesis.given(st.dates())
    def test_dates_match_isoformat(self, value: datetime.date):
        assert serializers.DateSerializer().serialize(dialects.SQLite(), value) == "'" + value.isoformat() + "'"

    @hypothesis.given(st.datetimes() | st.text())
    def test_date_rejects_datetime_and_str(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.DateSerializer().serialize(dialects.SQLite(), value)


class TestTimeSerializers:
    @pytest.mark.parametrize(
        ("d", "expected"),
        [
            (dialects.DuckDB(), "TIME E'13:45:30'"),
            (dialects.MsSQL(), "N'13:45:30'"),
            (dialects.MySQL(), "'13:45:30'"),
            (dialects.PostgreSQL(), "E'13:45:30'"),
            (dialects.SQLite(), "'13:45:30'"),
        ],
    )
    def test_time(self, d: dialects.Dialect, expected: str):
        assert serializers.TimeSerializer().serialize(d, datetime.time(13, 45, 30)) == expected

    def test_time_fraction(self):
        assert (
            serializers.TimeSerializer().serialize(dialects.DuckDB(), datetime.time(1, 2, 3, microsecond=456789))
            == "TIME E'01:02:03.456789'"
        )

    def test_unsupported(self):
        with pytest.raises(NotImplementedError):
            serializers.TimeSerializer().serialize(dialects.Oracle(), datetime.time(1, 2, 3))

    @hypothesis.given(st.times())
    def test_times_start_with_hms(self, value: datetime.time):
        rendered = serializers.TimeSerializer().serialize(dialects.DuckDB(), value)

        if value.microsecond:
            assert rendered.startswith(value.strftime("TIME E'%H:%M:%S.%f'").rstrip("0"))
        else:
            assert rendered.startswith(value.strftime("TIME E'%H:%M:%S'"))

    @hypothesis.given(st.dates())
    def test_time_rejects_date(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.TimeSerializer().serialize(dialects.DuckDB(), value)


_NAIVE = datetime.datetime(2024, 1, 15, 10, 30, 0)
_OFFSET = datetime.datetime(2024, 1, 15, 10, 30, 0, tzinfo=datetime.timezone(datetime.timedelta(hours=-5)))


class TestDatetimeSerializer:
    @pytest.mark.parametrize(
        ("d", "expected"),
        [
            (dialects.DuckDB(), "TIMESTAMP E'2024-01-15 10:30:00'"),
            (dialects.MsSQL(), "N'2024-01-15 10:30:00'"),
            (dialects.MySQL(), "'2024-01-15 10:30:00'"),
            (dialects.Oracle(), "'2024-01-15 10:30:00'"),
            (dialects.PostgreSQL(), "E'2024-01-15 10:30:00'"),
            (dialects.SQLite(), "'2024-01-15 10:30:00'"),
        ],
    )
    def test_datetime_naive(self, d: dialects.Dialect, expected: str):
        assert serializers.DatetimeSerializer().serialize(d, _NAIVE) == expected

    @pytest.mark.parametrize(
        ("d", "expected"),
        [
            (dialects.DuckDB(), "TIMESTAMPTZ E'2024-01-15 10:30:00-05:00'"),
            (dialects.MsSQL(), "N'2024-01-15 10:30:00-05:00'"),
            (dialects.MySQL(), "'2024-01-15 10:30:00-05:00'"),
            (dialects.Oracle(), "'2024-01-15 10:30:00-05:00'"),
            (dialects.PostgreSQL(), "E'2024-01-15 10:30:00-05:00'"),
            (dialects.SQLite(), "'2024-01-15 10:30:00-05:00'"),
        ],
    )
    def test_datetime_aware(self, d: dialects.Dialect, expected: str):
        assert serializers.DatetimeSerializer().serialize(d, _OFFSET) == expected

    def test_datetime_unix_timestamp(self):
        serializer = serializers.DatetimeSerializer()
        assert serializer.serialize(dialects.SQLite(), 0) == "'1970-01-01 00:00:00+00:00'"
        assert serializer.serialize(dialects.SQLite(), 0.5) == "'1970-01-01 00:00:00.500+00:00'"

    @hypothesis.given(st.datetimes(timezones=st.none()))
    def test_naive_datetimes_start_with_timestamp(self, value: datetime.datetime):
        rendered = serializers.DatetimeSerializer().serialize(dialects.SQLite(), value)

        strftime = value.strftime("%Y-%m-%d %H:%M:%S")

        # - On Windows / macOS .strftime(...) usually zero-pads years -> 0001-01-01.
        # - On Linux (glibc) .strftime(...) does not pad years -> 1-01-01
        #
        # Otherside, `chrono` crate always zero-pads years
        year, rest = strftime.split("-", 1)
        if len(year) < 4:
            year = year.zfill(4)
            strftime = f"{year}-{rest}"

        assert rendered[1:].startswith(strftime)

    @hypothesis.given(st.integers(min_value=-2_000_000_000, max_value=2_000_000_000))
    def test_unix_timestamps_in_range(self, value: int):
        rendered = serializers.DatetimeSerializer().serialize(dialects.SQLite(), value)
        assert len(rendered) >= 19

    @hypothesis.given(st.integers(min_value=10**18, max_value=10**30))
    def test_datetime_overflow(self, value: int):
        with pytest.raises(ValueError, match="out of range"):
            serializers.DatetimeSerializer().serialize(dialects.SQLite(), value)

    @hypothesis.given(st.dates() | st.text())
    def test_datetime_rejects_date_and_str(self, value: typing.Any):
        with pytest.raises(TypeError):
            serializers.DatetimeSerializer().serialize(dialects.SQLite(), value)


class TestUnspecifiedSerializer:
    @hypothesis.given(st.one_of(st.integers(), st.text(), st.none()))
    def test_uses_str(self, value: int | str | None):
        assert serializers.UnspecifiedSerializer().serialize(dialects.PostgreSQL(), value) == str(value)


class TestArraySerializer:
    @pytest.mark.parametrize(
        ("d", "expected", "empty", "nested"),
        [
            (
                dialects.DuckDB(),
                "array_value(1, 2, 3)",
                "array_value()",
                "array_value(array_value(1, 2), array_value(3))",
            ),
            (dialects.PostgreSQL(), "ARRAY[1, 2, 3]", "ARRAY[]", "ARRAY[ARRAY[1, 2], ARRAY[3]]"),
        ],
    )
    def test_renders_constructor(self, d: dialects.Dialect, expected: str, empty: str, nested: str):
        serializer = serializers.ArraySerializer(serializers.IntegerSerializer())
        assert serializer.serialize(d, [1, 2, 3]) == expected
        assert serializer.serialize(d, (1, 2, 3)) == expected
        assert serializer.serialize(d, []) == empty
        nested_serializer = serializers.ArraySerializer(serializers.ArraySerializer(serializers.IntegerSerializer()))
        assert nested_serializer.serialize(d, [[1, 2], [3]]) == nested

    def test_unsupported(self):
        for d in (dialects.Oracle(), dialects.MsSQL(), dialects.MySQL(), dialects.SQLite()):
            with pytest.raises(NotImplementedError, match="ARRAY literal"):
                serializers.ArraySerializer(serializers.IntegerSerializer()).serialize(d, [1, 2])

    @hypothesis.given(st.lists(st.integers(min_value=-(10**20), max_value=10**20), max_size=20))
    def test_lists_of_integers(self, value: list[int]):
        body = ", ".join(str(item) for item in value)
        assert (
            serializers.ArraySerializer(serializers.IntegerSerializer()).serialize(dialects.PostgreSQL(), value)
            == f"ARRAY[{body}]"
        )

    @hypothesis.given(st.text())
    def test_rejects_non_sequence(self, value: str):
        with pytest.raises(TypeError):
            serializers.ArraySerializer(serializers.IntegerSerializer()).serialize(dialects.PostgreSQL(), value)

    @hypothesis.given(st.lists(st.text(), min_size=1, max_size=5))
    def test_rejects_bad_element(self, value: list[str]):
        with pytest.raises(TypeError):
            serializers.ArraySerializer(serializers.IntegerSerializer()).serialize(dialects.PostgreSQL(), value)


class TestCustomSerializer:
    def test_receives_dialect_instance(self):
        seen: list[dialects.Dialect] = []

        def render(dialect: dialects.Dialect, obj: typing.Any) -> str:
            seen.append(dialect)
            return f"CUSTOM:{obj}"

        dialect = dialects.PostgreSQL()
        assert serializers.CustomSerializer(render).serialize(dialect, 1) == "CUSTOM:1"
        assert seen == [dialect]

    @hypothesis.given(st.integers())
    def test_returns_rendered_text(self, value: int):
        serializer = serializers.CustomSerializer(lambda _dialect, obj: f"N:{obj}")
        assert serializer.serialize(dialects.PostgreSQL(), value) == f"N:{value}"

    @hypothesis.given(st.integers())
    def test_must_return_str(self, value: int):
        serializer = serializers.CustomSerializer(lambda _dialect, _obj: value)
        with pytest.raises(TypeError):
            serializer.serialize(dialects.PostgreSQL(), "x")
