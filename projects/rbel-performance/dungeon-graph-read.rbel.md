# Prepared Dungeon Crawler graph read

Open the GM session on a fresh adventure graph before timing. The empty
inbox at checkpoint zero has a known version and payload.

```rbel code
(load "../../areas/cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set bench-gm (cwr/open--session dungeon-crawler/runtime dungeon-crawler/graph
                'gm 'gm-person-integration))
```

```rbel id=dungeon-read-resource example
(cwr/read--resource bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t))))
    (version_ref (lit num (+ nil (t)) (+ nil (t))))
    (data ((items nil))))
```
