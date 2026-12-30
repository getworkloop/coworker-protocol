import unittest

import httpx

from discover import discover


class DiscoveryTest(unittest.TestCase):
    def test_get_only(self):
        def respond(req):
            self.assertEqual(
                str(req.url), "https://mesh.test/.well-known/mesh-node.json"
            )
            self.assertEqual(req.method, "GET")
            self.assertNotIn("authorization", req.headers)
            return httpx.Response(
                200,
                json={
                    "settlement": {
                        "protocol": "bel-arbitrum-v0.2",
                        "chain": "eip155:31337",
                        "chain_id": 31337,
                        "bel_token": "a",
                        "splitter": "b",
                        "vouch": "c",
                        "merchant": "d",
                        "acquirer": "e",
                    }
                },
            )

        self.assertTrue(
            discover("https://mesh.test", httpx.MockTransport(respond))["discoveryOnly"]
        )
        for origin in [
            "http://mesh.test",
            "https://user@mesh.test",
            "https://mesh.test/post",
        ]:
            with self.assertRaises(ValueError):
                discover(origin, httpx.MockTransport(respond))

    def test_no_redirect(self):
        def redirect(req):
            return httpx.Response(302, headers={"Location": "https://elsewhere.test"})

        with self.assertRaises(httpx.HTTPStatusError):
            discover("https://mesh.test", httpx.MockTransport(redirect))
