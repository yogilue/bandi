#!/usr/bin/env python3
"""App-specific Taiwan wording / disambiguation overrides layered on top of OpenCC s2twp."""
from tw_convert import Converter, PrefixDict

# Character defaults that differ from OpenCC's first candidate (applied in the S->T stage).
ST_CHAR_OVERRIDES = {
    "台": "台",   # 平台 / 後台 (everyday Taiwan usage) rather than 臺
    "周": "週",   # quota labels: 週限額 / 每週
    "钟": "鐘",   # 分鐘 / 時鐘 (鍾 only for names)
    "签": "簽",   # 簽名 / 簽發 (標籤 handled by phrase)
}

# Extra Simplified-side phrases (fix mmseg mis-segmentation / protect words). Values are
# OpenCC-standard Traditional (they still pass through the Taiwan stage).
ST_PHRASE_OVERRIDES = {
    "并合并": "並合併",
    "私有云": "私有雲",
    "有云端": "有雲端",
    "轮回复": "輪回覆",
    "点回复": "點回覆",
    "收回复": "收回覆",
    "扩展名称": "擴展名稱",
    "取回复": "取回覆", "量回复": "量回覆", "请回复": "請回覆", "该回复": "該回覆",
    "并回复": "並回覆", "只回复": "只回覆", "文本回复": "文本回覆",
    "提交并": "提交並",
    "天后": "天後",
    # 周 keeps its form in these words
    "周围": "周圍", "周边": "周邊", "四周": "四周", "周到": "周到", "周全": "周全",
    "周转": "周轉", "周旋": "周旋", "周密": "周密", "周详": "周詳", "周遭": "周遭",
    # 钟 as 鍾
    "钟情": "鍾情", "钟爱": "鍾愛",
    "标签": "標籤", "书签": "書籤", "抽签": "抽籤",
    # keep 当前 / 获取 / 二维码 together (OpenCC has entries such as 的当, 未获, 于二 that split them)
    "的当前": "的當前", "非当前": "非當前", "空当前": "空當前", "定当前": "定當前", "明当前": "明當前",
    "未获取": "未獲取",
    "于二维码": "於二維碼",
}

# Taiwan wording stage: keys are OpenCC-standard Traditional (output of the S->T stage).
TW_PHRASE_OVERRIDES = {
    # keep (OpenCC's regional choice is wrong/odd for this UI)
    "呼出": "呼出",
    "點擊": "點擊",
    "綁定": "綁定",
    "權限": "權限",
    "實例": "實例",
    "參數": "參數",
    "適配器": "適配器",
    "贊助支持": "贊助支持",
    "一份支持": "一份支持",
    "支持項目": "支持專案",
    # better Taiwan wording
    "全局": "全域",
    "擴展": "擴充功能",
    "擴展程序": "擴充功能",
    "擴展能力": "擴充功能",
    "擴展名稱": "擴充功能名稱",
    "加載未打包的擴展程序": "載入未封裝項目",
    "開發者模式": "開發人員模式",
    "回調": "回呼",
    "端口": "連接埠",
    "串行": "循序",
    "發佈": "發布",
    "地址欄": "網址列",
    "社區": "社群",
    "支持": "支援",
    "銷燬": "銷毀",
    "鑑權": "驗證",
    "托盤": "系統匣",
    "系統托盤": "系統匣",
    "快捷鍵": "快速鍵",
    "導航": "導覽",
    "側欄": "側邊欄",
    "粘性": "黏性",
    "郵箱": "信箱",
    "手機號": "手機號碼",
    "流式": "串流",
    "自定義": "自訂",
    "文本": "文字",
    "響應": "回應",
    "拖拽": "拖曳",
    "進程": "處理程序",
    "社交": "社群",
    "常規": "一般",
    "並應用": "並套用",
    "」應用": "」套用",
    "自動應用": "自動套用",
    "應用並啟用": "套用並啟用",
    "只讀": "唯讀",
    "工具欄": "工具列",
    "套餐": "方案",
    "登錄態": "登入狀態",
    # the name of this edition: upstream's 叠号 is shown as 班底 in the Traditional Chinese interface
    "疊號": "班底",
    # second round of Taiwan wording (terms OpenCC leaves in mainland form)
    "類型": "類型",            # 型別 is only used for programming data types
    "局域網": "區域網路",
    "憑據": "憑證",
    "地址": "位址",            # every address in this app is a network address
    "令牌": "權杖",
    "訪問令牌": "存取權杖",
    "二維碼": "QR碼",
    "模板": "範本",
    "協議": "協定",            # always "protocol" here, never "agreement"
    "拉起": "開啟",
    "獲取": "取得",
    "獲取到": "取得",
    "未獲取到": "未取得",
    "當前": "目前",
    # ...but not when 當 belongs to the previous word (應當 前往, 相當 前衛, ...)
    "應當前": "應當前", "相當前": "相當前", "正當前": "正當前", "適當前": "適當前",
    "恰當前": "恰當前", "妥當前": "妥當前", "擔當前": "擔當前",
    # 地址 stays for postal and e-mail addresses
    "郵箱地址": "信箱地址", "郵件地址": "郵件地址", "信箱地址": "信箱地址", "通訊地址": "通訊地址",
    "收貨地址": "收貨地址", "帳單地址": "帳單地址", "家庭地址": "家庭地址", "公司地址": "公司地址",
    "詳細地址": "詳細地址",
    # 協議 stays when it means an agreement
    "用戶協議": "使用者協議", "隱私協議": "隱私協議", "許可協議": "授權協議", "同意協議": "同意協議",
    "端到端": "端對端",
    "客戶端": "用戶端",
    "客戶端密鑰": "用戶端密鑰",  # the name Google's console uses for "client secret"
    "應用類型": "應用程式類型",
    "應用專屬": "應用程式專屬",
    "「桌面應用」": "「電腦版應用程式」",  # Google's console label for the "Desktop app" client type
    # 通過 in the sense of "via" (as "pass" it stays 通過)
    "請通過": "請透過",
    "中通過": "中透過",
    "僅通過": "僅透過",
    "允許通過": "允許透過",
    "已通過 Cookie": "已透過 Cookie",
    "已通過 OpenAI": "已透過 OpenAI",
    "通過 WebView2": "透過 WebView2",
    "通過自建": "透過自建",
}

TW_CHAR_OVERRIDES = {"臺": "台", "賬": "帳"}

# Common words not present in the app's own strings but likely in runtime (backend / service)
# text; listing them here pulls the matching OpenCC phrase rules into the shipped table.
EXTRA_CORPUS = (
    "关系 干扰 干净 干燥 若干 干预 干涉 公里 制作 制造 定制 绘制 日历 尽管 尽量 尽快 收获 头发 理发 "
    "手表 冲洗 放松 轻松 松开 宽松 一只 委托 托管 布局 分布 公布 注释 注明 舍弃 特征 征求 皇后 游泳 "
    "仿佛 批准 不准 准许 复合 复数 复印 反复 答复 复查 复核 回复 复制 重复 复杂 注册 备注 分钟 合并 "
    "联系 发布 汇总 折叠 录制 取舍 并发 标签 签名 签发 每周 本周 上周 下周 周末 周期 一周 周年 "
    "了解 明了 什么 怎么 这么 那么 多么 干嘛 出发 头发 发现 历史 日历 历时 里面 这里 那里 哪里 心里 "
    "面向 方面 表面 只有 只要 只是 准备 标准 准确 系统 系列 联系人 云端 多云 几个 几乎 余额 剩余 "
    "台湾 平台 后台 前台 一台 冲突 计划 划分 方向 对于 关于 由于 用于 基于 属于 范围 规范 "
    "获得 获取 汇率 时钟 钟头 才能 刚才 松手 游戏 旅游 卷轴 宿舍 困难 采用 采集 占用 升级 愿意 "
    "胜利 欲望 一致 致谢 挂起 症状 杰出 咸味 姜汁 吊销 梁柱 尝试 确认 党派 万一 与其 丰富 "
    "体验 机器 网络 复原 恢复 修复 答案 采纳 托盘 销毁 鉴权 鉴定 借用 凭借 回调 回家 迂回 向导 "
    "别人 区别 个别 识别 特别 别扭 极限 积极 种类 播种 私有 模糊 闲置 了结 广播 广告 "
)


def make_converter(dict_dir):
    conv = Converter(dict_dir, custom_phrases=TW_PHRASE_OVERRIDES, custom_chars=TW_CHAR_OVERRIDES,
                     st_char_overrides=ST_CHAR_OVERRIDES)
    # layer the Simplified-side phrase overrides (they win over STPhrases)
    conv.stage1_phrases.update(ST_PHRASE_OVERRIDES)
    conv._p1 = PrefixDict(conv.stage1_phrases)
    return conv
