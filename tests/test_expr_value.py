import datetime
import decimal
import uuid

import pytest

from rapidquery.dialects import PostgreSQL
from rapidquery.exceptions import SerializeError
from rapidquery.expr import Expr, Value
from rapidquery.serializers import (
    ArraySerializer,
    BitSerializer,
    BooleanSerializer,
    BytesSerializer,
    CustomSerializer,
    DateSerializer,
    DatetimeSerializer,
    FloatSerializer,
    IntegerSerializer,
    JsonSerializer,
    Serializer,
    StringSerializer,
    TimeSerializer,
    UnspecifiedSerializer,
    UuidSerializer,
)
from tests.conftest import USING_ORJSON

INFER_TEST_CASES: dict[type[Serializer], list[object]] = {
    IntegerSerializer: [1, 18_446_744_073_709_551_615, -1],
    FloatSerializer: [1.0, decimal.Decimal("1.0"), decimal.Decimal(1)],
    BooleanSerializer: [True, False],
    StringSerializer: ["string"],
    UuidSerializer: [uuid.UUID("58073209-2238-4d99-9e74-1bc21110393b")],
    BytesSerializer: [b"bytes"],
    BitSerializer: [],
    JsonSerializer: [[], {}, {"OK": 1}],
    DateSerializer: [datetime.date(2026, 10, 3)],
    TimeSerializer: [datetime.time(10, 23)],
    DatetimeSerializer: [datetime.datetime(2026, 10, 3, 23, 42, 34)],
    UnspecifiedSerializer: [datetime.timezone.utc],
    ArraySerializer: [],
}

if USING_ORJSON:
    INFER_TEST_CASES[JsonSerializer].append({"OK": datetime.datetime(2026, 10, 3, 23, 42, 34)})
    INFER_TEST_CASES[JsonSerializer].append({"OK": uuid.UUID("58073209-2238-4d99-9e74-1bc21110393b")})


class TestValueConstruction:
    def test_new_overload_1(self):
        val = Value(1)
        assert isinstance(val, Expr)
        assert val.get_object() == 1
        assert isinstance(val.get_serializer(), IntegerSerializer)

    def test_new_overload_2(self):
        val = Value(1, JsonSerializer())
        assert isinstance(val, Expr)
        assert val.get_object() == 1
        assert isinstance(val.get_serializer(), JsonSerializer)

    @pytest.mark.parametrize(
        "serializer_cls, value",
        [
            pytest.param(cls, value, id=f"{cls.__name__}-{value!r}")
            for cls, values in INFER_TEST_CASES.items()
            for value in values
        ],
    )
    def test_infers(self, serializer_cls: type[Serializer], value: object):
        val = Value(value)
        assert val.get_object() == value
        assert isinstance(val.get_serializer(), serializer_cls)

    def test_wrap_inner(self):
        inner = Value(object(), UnspecifiedSerializer())
        outer = Value(inner)

        assert inner.get_object() is outer.get_object()
        assert inner.get_serializer() == outer.get_serializer()

    def test_wrap_trick_to_change_serializer(self):
        inner = Value(object(), JsonSerializer())
        outer = Value(inner, UnspecifiedSerializer())

        assert inner.get_object() is outer.get_object()
        assert isinstance(inner.get_serializer(), JsonSerializer)
        assert isinstance(outer.get_serializer(), UnspecifiedSerializer)


class TestValueToSql:
    def test_integer_literal(self):
        assert Value(42).to_sql(PostgreSQL()) == "42"

    def test_string_literal_matches_string_serializer(self):
        assert Value("hi").to_sql(PostgreSQL()) == StringSerializer().serialize(PostgreSQL(), "hi")

    def test_none_is_null(self):
        assert Value(None).to_sql(PostgreSQL()) == "NULL"

    def test_propagates_serializer_type_error(self):
        with pytest.raises(SerializeError):
            val = Value("not an int", IntegerSerializer())  # type: ignore
            val.to_sql(PostgreSQL())


class TestSerializerProtocol:
    def test_classvar_attribute(self):

        class Unk:
            __serializer__: Serializer = CustomSerializer["Unk"](lambda _, x: str(x))

            def __str__(self) -> str:
                return "UNK"

        val = Value(Unk())
        assert isinstance(val.get_serializer(), CustomSerializer)
        assert val.to_sql(PostgreSQL()) == "UNK"

    def test_property(self):

        class Unk:
            @property
            def __serializer__(self):
                return CustomSerializer["Unk"](lambda _, x: str(x))

            def __str__(self) -> str:
                return "UNK"

        val = Value(Unk())
        assert isinstance(val.get_serializer(), CustomSerializer)
        assert val.to_sql(PostgreSQL()) == "UNK"

    def test_invalid_attribute(self):

        class Unk:
            __serializer__ = 10

        with pytest.raises(TypeError, match="int"):
            _ = Value(Unk())

    def test_attribute_error(self):

        class Unk:
            def __str__(self) -> str:
                return "UNK"

        val = Value(Unk())
        assert isinstance(val.get_serializer(), UnspecifiedSerializer)
        assert val.to_sql(PostgreSQL()) == "UNK"

    def test_protocol_priority(self):

        class String(str):
            __serializer__ = IntegerSerializer()

        val = Value(String("test"))
        assert isinstance(val.get_serializer(), IntegerSerializer)

        class Integer(int):
            __serializer__ = UnspecifiedSerializer()

        val = Value(Integer(1))
        assert isinstance(val.get_serializer(), UnspecifiedSerializer)

        class Blob(bytes):
            __serializer__ = FloatSerializer()

        val = Value(Blob(b"test"))
        assert isinstance(val.get_serializer(), FloatSerializer)
