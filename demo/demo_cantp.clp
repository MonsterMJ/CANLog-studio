{
  "name": "DemoCanTp",
  "buses": [
    {
      "name": "Diagnostic",
      "channel": 4,
      "kind": "Can",
      "dbc": null
    }
  ],
  "can_tp": [
    {
      "enabled": true,
      "name": "诊断节点 A",
      "channel": 4,
      "extended": false,
      "groups": [
        {
          "req_id": 2016,
          "resp_id": 2024,
          "func_id": 2015
        },
        {
          "req_id": 2017,
          "resp_id": 2025
        }
      ]
    },
    {
      "enabled": true,
      "name": "扩展诊断节点 B",
      "channel": 4,
      "extended": true,
      "groups": [
        {
          "req_id": 416944369,
          "resp_id": 417001744
        }
      ]
    }
  ]
}
