{
  "name": "DemoCanTp",
  "buses": [
    {
      "name": "Powertrain",
      "channel": 1,
      "kind": "Can",
      "dbc": "powertrain.dbc"
    }
  ],
  "can_tp": [
    {
      "enabled": true,
      "name": "诊断节点 A",
      "channel": 1,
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
      "channel": 1,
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
