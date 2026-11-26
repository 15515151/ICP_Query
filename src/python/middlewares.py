# -*- coding: utf-8 -*-
"""
中间件模块
包含各种请求处理中间件
"""
from functools import wraps
import asyncio
import json
from aiohttp import web
from mlog import logger
from load_config import config
from auth import auth_enabled, is_public_path, keys_ready, resolve_user


# 跨域参数
CORS_HEADERS = {
    "Access-Control-Allow-Origin": "*",
    "Access-Control-Allow-Methods": "GET, POST, PUT, DELETE, OPTIONS",
    "Access-Control-Allow-Headers": "Authorization, Content-Type, X-API-Key, Accept",
    "Access-Control-Expose-Headers": ("X-RateLimit-Limit, X-RateLimit-Remaining, X-RateLimit-Reset, "
                                   "X-RateLimit-Daily-Limit, X-RateLimit-Daily-Remaining, X-RateLimit-Daily-Reset, Retry-After"),
    "Server": "are you ok?",
}


def _safe_json_dumps(obj):
    """安全的 JSON 序列化函数，Bug 4 修复"""
    try:
        return json.dumps(obj, ensure_ascii=False)
    except (TypeError, ValueError) as e:
        try:
            if isinstance(obj, dict):
                return json.dumps({str(k): str(v) for k, v in obj.items()}, ensure_ascii=False)
            else:
                return json.dumps({"error": "无法序列化数据", "type": str(type(obj))}, ensure_ascii=False)
        except Exception:
            return '{"code": 500, "message": "JSON 序列化失败"}'


def jsondump(func):
    """异步 json 序列化装饰器"""
    @wraps(func)
    async def wrapper(*args, **kwargs):
        result = await func(*args, **kwargs)
        try:
            json_text = _safe_json_dumps(result)
            return web.Response(
                text=json_text,
                content_type='application/json',
                charset='utf-8'
            )
        except Exception as e:
            logger.error(f"JSON 响应生成失败：{e}")
            return web.Response(
                text='{"code": 500, "message": "内部服务器错误"}',
                content_type='application/json',
                charset='utf-8',
                status=500
            )
    return wrapper


# 封装一下 web.json_response
wj = lambda *args, **kwargs: web.json_response(*args, **kwargs)


@web.middleware
async def auth_middleware(request, handler):
    """账号鉴权中间件"""
    if request.method == "OPTIONS":
        return await handler(request)
    path = request.path
    management = path == '/api/keys' or path.startswith('/api/keys/')
    bearer = request.headers.get('Authorization', '').split(None, 1)
    key = request.headers.get('X-API-Key')
    if key is None and len(bearer) == 2 and bearer[0].lower() == 'bearer' and bearer[1].startswith('icp_'):
        key = bearer[1]

    def deny(status, message, headers=None):
        return wj({'code': status, 'message': message}, status=status,
                  headers={**CORS_HEADERS, 'Cache-Control': 'no-store', **(headers or {})})

    if key is not None:
        if not auth_enabled():
            return deny(403, '请先启用账号认证')
        if not keys_ready():
            return deny(403, '请先更换默认会话签名密钥 auth.secret')
        kind = request.match_info.get('path')
        if (request.method not in ('GET', 'POST') or path != f'/query/{kind}' or
                kind not in ('web', 'app', 'mapp', 'kapp', 'bweb', 'bapp', 'bmapp', 'bkapp')):
            return deny(403, 'API 密钥仅可用于单次查询接口')
        if len(key) != 68 or not key.startswith('icp_'):
            return deny(401, '密钥无效或已停用')
        owners = {user['username'] for user in config.auth.users}
        try:
            status, headers = await asyncio.to_thread(request.app['db'].api_keys.consume, key, owners)
        except Exception:
            logger.exception('密钥鉴权存储不可用')
            return deny(503, '密钥服务暂不可用')
        if status == 429:
            return deny(status, '今日限额已用尽' if headers['X-RateLimit-Daily-Remaining'] == '0' else '本分钟限额已用尽', headers)
        if status != 200:
            return deny(status, '密钥无效或已停用', headers)
        request['api_key_query'] = True
        response = await handler(request)
        response.headers.update(headers)
        response.headers['Cache-Control'] = 'no-store'
        return response
    if not auth_enabled():
        if management:
            return deny(403, '请先启用账号认证并登录，再管理密钥')
        return await handler(request)
    if is_public_path(path, request.method):
        return await handler(request)
    user = resolve_user(request)
    if not user:
        # HTML 首页返回 401 JSON，前端展示登录页
        return wj(
            {"code": 401, "message": "未登录或会话已过期"},
            status=401,
            headers=CORS_HEADERS,
        )
    request["user"] = user
    if management and not keys_ready():
        return deny(403, '请先更换默认会话签名密钥 auth.secret')
    return await handler(request)


@web.middleware
async def options_middleware(request, handler):
    """处理 OPTIONS 和跨域的中间件"""
    if request.method == "OPTIONS":
        return wj(headers=CORS_HEADERS)

    try:
        response = await handler(request)
        if hasattr(response, "headers"):
            response.headers.update(CORS_HEADERS)
            return response
        elif not hasattr(response, "status"):
            return web.Response(text=str(response), headers=CORS_HEADERS)
        else:
            return response
    except web.HTTPException as ex:
        if ex.status == 404:
            return wj(
                {
                    "code": ex.status,
                    "msg": f"查询请访问 http://{config.system.host}:{config.system.port}",
                },
                headers=CORS_HEADERS,
            )
        return wj({"code": ex.status, "msg": ex.reason}, headers=CORS_HEADERS)
    except Exception as e:
        logger.error(f"中间件处理请求时出错：{e}")
        return wj({"code": 500, "msg": str(e)}, headers=CORS_HEADERS)
