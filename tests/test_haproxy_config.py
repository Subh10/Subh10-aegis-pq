import unittest
from pathlib import Path

from scripts.validate_haproxy_config import validate

CONFIG = Path("deploy/haproxy/aegis-tcp.cfg").read_text(encoding="utf-8")


class HaProxyPolicyTests(unittest.TestCase):
    def test_reference_config_passes(self):
        self.assertEqual(validate(CONFIG), [])

    def test_rejects_tls_termination(self):
        mutated = CONFIG.replace("bind :443", "bind :443 ssl crt /etc/ssl/private.pem")
        self.assertTrue(any("prohibited" in error for error in validate(mutated)))

    def test_rejects_http_mode(self):
        mutated = CONFIG.replace("mode tcp", "mode http", 1)
        self.assertTrue(any("prohibited" in error for error in validate(mutated)))

    def test_rejects_proxy_protocol(self):
        mutated = CONFIG.replace(
            "server destination 10.0.0.20:443 check",
            "server destination 10.0.0.20:443 check send-proxy-v2",
        )
        self.assertTrue(any("prohibited" in error for error in validate(mutated)))

    def test_rejects_unapproved_header_manipulation(self):
        mutated = CONFIG.replace(
            "default_backend aegis_destination",
            "http-request set-header X-Identity forged\ndefault_backend aegis_destination",
        )
        errors = validate(mutated)
        self.assertTrue(any("prohibited" in error for error in errors))

    def test_rejects_missing_backend(self):
        mutated = CONFIG.replace("backend aegis_destination\n", "")
        self.assertTrue(validate(mutated))


if __name__ == "__main__":
    unittest.main()
