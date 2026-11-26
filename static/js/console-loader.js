try {
    const { default: init } = await import('/static/wasm/console.js');
    await init();
} catch {
    const status = document.getElementById('boot-status');
    if (status) status.textContent = '工作台载入失败，请刷新页面或使用兼容工具。';
}
