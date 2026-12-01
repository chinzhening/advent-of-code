import pytest

from submit import classify


@pytest.mark.parametrize(
    "message, expected",
    [
        ("That's the right answer! You are one gold star closer.", ("correct", 0)),
        ("That's not the right answer. Please wait one minute.", ("wrong", 60)),
        ("That's not the right answer; please wait 5 minutes.", ("wrong", 300)),
        ("You gave an answer too recently. You have 4m 5s left to wait.", ("cooldown", 245)),
        ("You gave an answer too recently. You have 30s left to wait.", ("cooldown", 30)),
        ("You don't seem to be solving the right level.", ("wrong-level", 0)),
        ("Something else", ("unknown", 0)),
    ],
)
def test_classify(message, expected):
    assert classify(message) == expected