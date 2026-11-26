# ICP_Query Python 源码

不需要修改源码时，可直接使用 [GHCR 镜像部署](../../README.md#ghcr-镜像部署)，其中已包含 WebAssembly 工作台。

在仓库根目录运行（读取根目录 `config.yml`、`templates/`、`static/`）：

```bash
pip install -r src/python/requirements.txt
python src/python/icpApi.py
```

或在本目录将仓库根加入 `PYTHONPATH` 后运行 `python icpApi.py`。
