"""The loopback server as another program of the computer reaches it."""
import socket
import urllib.request


def free_port() -> int:
    """A port of 127.0.0.1 that nothing listens on now."""
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def page_of(address: str) -> str:
    """The body of the address (http, this computer only), an error when it is not answered with 200."""
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    with opener.open(address, timeout=10) as answer:
        return answer.read().decode("utf-8")
