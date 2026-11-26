import asyncio
from aiohttp import web

routes = web.RouteTableDef()


def reply(status, **fields):
    return web.json_response({'code': status, **fields}, status=status, headers={'Cache-Control': 'no-store'})


def key_spec(data):
    if not isinstance(data, dict):
        return None
    name = data.get('name')
    rpm = data.get('rpm')
    daily_limit = data.get('daily_limit')
    enabled = data.get('enabled')
    if not isinstance(name, str) or not 1 <= len(name.strip()) <= 64:
        return None
    if type(rpm) is not int or not 1 <= rpm <= 600 or ('enabled' in data and not isinstance(enabled, bool)):
        return None
    if 'daily_limit' in data and (type(daily_limit) is not int or not 1 <= daily_limit <= 864000):
        return None
    return name.strip(), rpm, daily_limit, enabled


@routes.get('/api/keys', allow_head=False)
async def list_keys(request):
    keys = await asyncio.to_thread(request.app['db'].api_keys.list_for, request['user'])
    return reply(200, data=keys)


@routes.post('/api/keys')
@routes.put('/api/keys/{key_id}')
async def save_key(request):
    if request.content_type != 'application/json':
        return reply(415, message='请使用 application/json')
    try:
        spec = key_spec(await request.json())
    except (ValueError, UnicodeError):
        spec = None
    if not spec:
        return reply(400, message='名称须为 1 至 64 个字符，分钟限额为 1–600，每日限额为 1–864000，限额须为整数，enabled 须为布尔值')
    store = request.app['db'].api_keys
    if request.method == 'POST':
        result = await asyncio.to_thread(store.create, request['user'], *spec)
        return reply(201, data=result)
    if await asyncio.to_thread(store.update, request['user'], request.match_info['key_id'], *spec):
        return reply(200)
    return reply(404, message='密钥不存在')


@routes.delete('/api/keys/{key_id}')
async def revoke_key(request):
    if await asyncio.to_thread(request.app['db'].api_keys.revoke, request['user'], request.match_info['key_id']):
        return reply(200)
    return reply(404, message='密钥不存在')
