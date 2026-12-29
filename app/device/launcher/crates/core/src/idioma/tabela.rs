//! As traduções, uma linha por chave e dez colunas por linha.
//!
//! Separadas do código (`idioma.rs`) porque são dados: revisar um idioma é
//! ler esta tabela, e nenhum `match` deveria estar no meio dela. A ordem das
//! linhas tem de casar com o enum `Chave`; o teste
//! `toda_chave_da_tabela_bate_com_o_enum` reprova uma linha fora de ordem —
//! a consulta é por índice, então a posição é o contrato.

/// Uma linha por chave, dez colunas por linha — na ordem de [`Idioma::TODOS`].
///
/// Manter a tradução ao lado do original é o que permite revisar um idioma sem
/// abrir outro arquivo. A ordem das linhas tem de casar com a do enum; há teste.
pub static TEXTOS: &[(&str, [&str; 10])] = &[
    // ── abas ─────────────────────────────────────────────────
    ("tab.home", ["Home", "主页", "होम", "Inicio", "Accueil", "الرئيسية", "হোম", "Início", "Главная", "ہوم"]),
    ("tab.library", ["Games", "游戏", "गेम", "Juegos", "Jeux", "الألعاب", "গেম", "Jogos", "Игры", "گیمز"]),
    ("tab.apps", ["Apps", "应用", "ऐप्स", "Apps", "Apps", "التطبيقات", "অ্যাপ", "Apps", "Приложения", "ایپس"]),
    ("tab.settings", ["Settings", "设置", "सेटिंग्स", "Ajustes", "Réglages", "الإعدادات", "সেটিংস", "Config", "Настройки", "ترتیبات"]),

    // ── dicas do rodapé ──────────────────────────────────────
    ("hint.navigate", ["Navigate", "浏览", "नेविगेट करें", "Navegar", "Naviguer", "تنقّل", "নেভিগেট", "Navegar", "Навигация", "نیویگیٹ کریں"]),
    ("hint.select", ["Select", "选择", "चुनें", "Seleccionar", "Choisir", "اختر", "নির্বাচন", "Selecionar", "Выбрать", "منتخب کریں"]),
    ("hint.back", ["Back", "返回", "वापस", "Volver", "Retour", "رجوع", "ফিরুন", "Voltar", "Назад", "واپس"]),
    ("hint.adjust", ["Adjust", "调整", "समायोजित करें", "Ajustar", "Régler", "اضبط", "সমন্বয়", "Ajustar", "Изменить", "ایڈجسٹ کریں"]),
    ("hint.close", ["Close", "关闭", "बंद करें", "Cerrar", "Fermer", "إغلاق", "বন্ধ", "Fechar", "Закрыть", "بند کریں"]),
    ("hint.action", ["Action", "操作", "क्रिया", "Acción", "Action", "إجراء", "ক্রিয়া", "Ação", "Действие", "عمل"]),
    ("hint.confirm", ["Confirm", "确认", "पुष्टि करें", "Confirmar", "Confirmer", "تأكيد", "নিশ্চিত করুন", "Confirmar", "Подтвердить", "تصدیق کریں"]),
    ("hint.cancel", ["Cancel", "取消", "रद्द करें", "Cancelar", "Annuler", "إلغاء", "বাতিল", "Cancelar", "Отмена", "منسوخ کریں"]),
    ("hint.connect", ["Connect", "连接", "कनेक्ट करें", "Conectar", "Connecter", "اتصال", "সংযোগ", "Conectar", "Подключить", "جڑیں"]),
    ("hint.network", ["Network", "网络", "नेटवर्क", "Red", "Réseau", "شبكة", "নেটওয়ার্ক", "Rede", "Сеть", "نیٹ ورک"]),
    ("hint.type", ["Type", "输入", "लिखें", "Escribir", "Saisir", "اكتب", "লিখুন", "Digitar", "Ввод", "لکھیں"]),
    ("hint.show", ["Show", "显示", "दिखाएँ", "Mostrar", "Afficher", "أظهر", "দেখান", "Mostrar", "Показать", "دکھائیں"]),
    ("hint.pair", ["Pair", "配对", "पेयर करें", "Emparejar", "Appairer", "إقران", "পেয়ার", "Parear", "Сопрячь", "پیئر کریں"]),
    ("hint.device", ["Device", "设备", "डिवाइस", "Dispositivo", "Appareil", "جهاز", "ডিভাইস", "Aparelho", "Устройство", "ڈیوائس"]),
    ("hint.enter", ["Enter", "进入", "प्रवेश", "Entrar", "Entrer", "دخول", "প্রবেশ", "Entrar", "Войти", "داخل جائیں"]),
    ("hint.category", ["Category", "分类", "श्रेणी", "Categoría", "Catégorie", "فئة", "বিভাগ", "Categoria", "Раздел", "زمرہ"]),
    ("hint.tab", ["Tab", "标签页", "टैब", "Pestaña", "Onglet", "تبويب", "ট্যাব", "Aba", "Вкладка", "ٹیب"]),
    ("hint.quick", ["Quick", "快捷", "त्वरित", "Rápido", "Rapide", "سريع", "দ্রুত", "Ajustes", "Быстро", "فوری"]),
    ("hint.categories", ["Categories", "分类", "श्रेणियाँ", "Categorías", "Catégories", "الفئات", "বিভাগ", "Categorias", "Разделы", "زمرے"]),
    ("hint.open", ["Open", "打开", "खोलें", "Abrir", "Ouvrir", "فتح", "খুলুন", "Abrir", "Открыть", "کھولیں"]),
    ("hint.play", ["Play", "开始", "खेलें", "Jugar", "Jouer", "العب", "খেলুন", "Jogar", "Играть", "کھیلیں"]),
    ("hint.details", ["Details", "详情", "विवरण", "Detalles", "Détails", "تفاصيل", "বিবরণ", "Detalhes", "Подробнее", "تفصیلات"]),
    ("hint.search", ["Search", "搜索", "खोजें", "Buscar", "Rechercher", "بحث", "খুঁজুন", "Buscar", "Поиск", "تلاش"]),
    ("hint.filter", ["Filter", "筛选", "फ़िल्टर", "Filtro", "Filtre", "تصفية", "ফিল্টার", "Filtro", "Фильтр", "فلٹر"]),
    ("hint.choose", ["Choose", "选择", "चुनें", "Elegir", "Choisir", "اختر", "বেছে নিন", "Escolher", "Выбрать", "منتخب کریں"]),

    // ── telas vazias ─────────────────────────────────────────
    ("home.empty.title", ["No game installed.", "没有安装游戏。", "कोई गेम इंस्टॉल नहीं है।", "No hay juegos instalados.", "Aucun jeu installé.", "لا توجد ألعاب مثبتة.", "কোনো গেম ইনস্টল নেই।", "Nenhum jogo instalado.", "Игры не установлены.", "کوئی گیم انسٹال نہیں ہے۔"]),
    ("home.empty.hint", ["the launcher looks in /opt/giochi/games and /user/games", "启动器查找 /opt/giochi/games 和 /user/games", "लॉन्चर /opt/giochi/games और /user/games में देखता है", "el launcher busca en /opt/giochi/games y /user/games", "le launcher cherche dans /opt/giochi/games et /user/games", "يبحث المشغّل في ‎/opt/giochi/games و‎/user/games", "লঞ্চার /opt/giochi/games ও /user/games দেখে", "o launcher procura em /opt/giochi/games e /user/games", "лаунчер ищет в /opt/giochi/games и /user/games", "لانچر /opt/giochi/games اور /user/games دیکھتا ہے"]),
    ("home.play", ["Play", "开始游戏", "खेलें", "Jugar", "Jouer", "العب", "খেলুন", "Jogar", "Играть", "کھیلیں"]),
    ("library.title", ["LIBRARY", "游戏库", "गेम लाइब्रेरी", "BIBLIOTECA", "BIBLIOTHÈQUE", "المكتبة", "লাইব্রেরি", "BIBLIOTECA", "БИБЛИОТЕКА", "لائبریری"]),
    ("library.empty", ["No game in this category", "此分类没有游戏", "इस श्रेणी में कोई गेम नहीं", "No hay juegos en esta categoría", "Aucun jeu dans cette catégorie", "لا توجد ألعاب في هذه الفئة", "এই বিভাগে কোনো গেম নেই", "Nenhum jogo nesta categoria", "Нет игр в этой категории", "اس زمرے میں کوئی گیم نہیں"]),
    ("apps.empty.title", ["No app installed.", "没有安装应用。", "कोई ऐप इंस्टॉल नहीं है।", "No hay apps instaladas.", "Aucune app installée.", "لا توجد تطبيقات مثبتة.", "কোনো অ্যাপ ইনস্টল নেই।", "Nenhum app instalado.", "Приложения не установлены.", "کوئی ایپ انسٹال نہیں ہے۔"]),
    ("apps.empty.hint", ["the launcher looks in /opt/giochi/apps and /user/apps", "启动器查找 /opt/giochi/apps 和 /user/apps", "लॉन्चर /opt/giochi/apps और /user/apps में देखता है", "el launcher busca en /opt/giochi/apps y /user/apps", "le launcher cherche dans /opt/giochi/apps et /user/apps", "يبحث المشغّل في ‎/opt/giochi/apps و‎/user/apps", "লঞ্চার /opt/giochi/apps ও /user/apps দেখে", "o launcher procura em /opt/giochi/apps e /user/apps", "лаунчер ищет в /opt/giochi/apps и /user/apps", "لانچر /opt/giochi/apps اور /user/apps دیکھتا ہے"]),

    // ── filtros e desempenho ─────────────────────────────────
    ("filter.all", ["All", "全部", "सभी", "Todos", "Tous", "الكل", "সব", "Todos", "Все", "سب"]),
    ("filter.favorites", ["Favorites", "收藏", "पसंदीदा", "Favoritos", "Favoris", "المفضلة", "প্রিয়", "Favoritos", "Избранное", "پسندیدہ"]),
    ("filter.recent", ["Recent", "最近", "हाल के", "Recientes", "Récents", "الأحدث", "সাম্প্রতিক", "Recentes", "Недавние", "حالیہ"]),
    ("perf.eco", ["Eco", "节能", "इको", "Eco", "Éco", "اقتصادي", "ইকো", "Eco", "Эко", "ایکو"]),
    ("perf.balanced", ["Balanced", "均衡", "संतुलित", "Equilibrado", "Équilibré", "متوازن", "ভারসাম্য", "Equilibrado", "Сбалансированный", "متوازن"]),
    ("perf.boost", ["Boost", "性能", "बूस्ट", "Turbo", "Turbo", "تعزيز", "বুস্ট", "Turbo", "Турбо", "بوسٹ"]),

    // ── categorias de configuração ───────────────────────────
    ("set.appearance", ["Appearance", "外观", "रूप", "Apariencia", "Apparence", "المظهر", "চেহারা", "Aparência", "Оформление", "ظاہری شکل"]),
    ("set.sound", ["Sound", "声音", "ध्वनि", "Sonido", "Son", "الصوت", "শব্দ", "Som", "Звук", "آواز"]),
    ("set.network", ["Network & BT", "网络与蓝牙", "नेटवर्क और ब्लूटूथ", "Red y BT", "Réseau et BT", "الشبكة والبلوتوث", "নেটওয়ার্ক ও ব্লুটুথ", "Rede e BT", "Сеть и BT", "نیٹ ورک اور بلوٹوتھ"]),
    ("set.controller", ["Controller", "手柄", "कंट्रोलर", "Mando", "Manette", "ذراع التحكم", "কন্ট্রোলার", "Controle", "Геймпад", "کنٹرولر"]),
    ("set.system", ["System", "系统", "सिस्टम", "Sistema", "Système", "النظام", "সিস্টেম", "Sistema", "Система", "سسٹم"]),
    ("set.about", ["About", "关于", "परिचय", "Acerca de", "À propos", "حول", "পরিচিতি", "Sobre", "О программе", "تعارف"]),

    // ── linhas de configuração ───────────────────────────────
    ("set.theme", ["Theme", "主题", "थीम", "Tema", "Thème", "السمة", "থিম", "Tema", "Тема", "تھیم"]),
    ("set.language", ["Language", "语言", "भाषा", "Idioma", "Langue", "اللغة", "ভাষা", "Idioma", "Язык", "زبان"]),
    ("set.scale", ["Scale", "缩放", "स्केल", "Escala", "Échelle", "المقياس", "স্কেল", "Escala", "Масштаб", "پیمانہ"]),
    ("set.scale.value", ["follows the panel", "跟随屏幕", "पैनल के अनुसार", "sigue al panel", "suit l'écran", "يتبع الشاشة", "প্যানেল অনুযায়ী", "acompanha o painel", "по размеру экрана", "پینل کے مطابق"]),
    ("set.volume", ["Master volume", "主音量", "मुख्य वॉल्यूम", "Volumen general", "Volume général", "مستوى الصوت", "মাস্টার ভলিউম", "Volume geral", "Общая громкость", "مجموعی آواز"]),
    ("set.output", ["Default output", "默认输出", "डिफ़ॉल्ट आउटपुट", "Salida predeterminada", "Sortie par défaut", "الخرج الافتراضي", "ডিফল্ট আউটপুট", "Saída padrão", "Выход по умолчанию", "ڈیفالٹ آؤٹ پٹ"]),
    ("set.output.value", ["Stereo speaker", "立体声扬声器", "स्टीरियो स्पीकर", "Altavoz estéreo", "Haut-parleur stéréo", "مكبر صوت ستيريو", "স্টেরিও স্পিকার", "Alto-falante estéreo", "Стереодинамик", "سٹیریو اسپیکر"]),
    ("wifi", ["Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi"]),
    ("bluetooth", ["Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth"]),
    ("set.no_radio", ["no radio on this device", "此设备没有无线模块", "इस डिवाइस में रेडियो नहीं है", "sin radio en este dispositivo", "pas de radio sur cet appareil", "لا يوجد راديو في هذا الجهاز", "এই ডিভাইসে রেডিও নেই", "sem rádio neste aparelho", "в этом устройстве нет радио", "اس ڈیوائس میں ریڈیو نہیں ہے"]),
    ("set.not_connected", ["not connected", "未连接", "कनेक्ट नहीं है", "sin conexión", "non connecté", "غير متصل", "সংযুক্ত নয়", "não conectado", "не подключено", "منسلک نہیں"]),
    ("set.version", ["Version", "版本", "संस्करण", "Versión", "Version", "الإصدار", "সংস্করণ", "Versão", "Версия", "ورژن"]),
    ("set.performance", ["Performance", "性能", "प्रदर्शन", "Rendimiento", "Performance", "الأداء", "পারফরম্যান্স", "Desempenho", "Производительность", "کارکردگی"]),

    // ── mapa do controle ─────────────────────────────────────
    ("ctrl.confirm", ["Confirm", "确认", "पुष्टि", "Confirmar", "Confirmer", "تأكيد", "নিশ্চিত", "Confirmar", "Подтвердить", "تصدیق"]),
    ("ctrl.back", ["Back", "返回", "वापस", "Volver", "Retour", "رجوع", "ফিরুন", "Voltar", "Назад", "واپس"]),
    ("ctrl.details", ["Details", "详情", "विवरण", "Detalles", "Détails", "تفاصيل", "বিবরণ", "Detalhes", "Подробнее", "تفصیلات"]),
    ("ctrl.search", ["Search", "搜索", "खोज", "Buscar", "Rechercher", "بحث", "খোঁজ", "Buscar", "Поиск", "تلاش"]),
    ("ctrl.switch_tab", ["Switch tab", "切换标签页", "टैब बदलें", "Cambiar pestaña", "Changer d'onglet", "تبديل التبويب", "ট্যাব বদলান", "Trocar aba", "Сменить вкладку", "ٹیب بدلیں"]),
    ("ctrl.quick", ["Quick settings", "快捷设置", "त्वरित सेटिंग्स", "Ajustes rápidos", "Réglages rapides", "إعدادات سريعة", "দ্রুত সেটিংস", "Ajustes rápidos", "Быстрые настройки", "فوری ترتیبات"]),
    ("ctrl.power", ["Power menu", "电源菜单", "पावर मेनू", "Menú de energía", "Menu d'alimentation", "قائمة الطاقة", "পাওয়ার মেনু", "Menu de energia", "Меню питания", "پاور مینو"]),
    ("ctrl.test", ["Test controller", "测试手柄", "कंट्रोलर परीक्षण", "Probar mando", "Tester la manette", "اختبار وحدة التحكم", "কন্ট্রোলার পরীক্ষা", "Testar controle", "Проверка геймпада", "کنٹرولر ٹیسٹ"]),

    // ── sobre ────────────────────────────────────────────────
    ("about.1", ["Giochi Launcher — SDL2 with its own renderer.", "Giochi Launcher — SDL2，自带渲染器。", "Giochi Launcher — SDL2 com renderizador próprio.", "Giochi Launcher — SDL2 con renderizador propio.", "Giochi Launcher — SDL2 avec rendu maison.", "Giochi Launcher — SDL2 برسم خاص.", "Giochi Launcher — SDL2 নিজস্ব রেন্ডারার।", "Giochi Launcher — SDL2 com renderer próprio.", "Giochi Launcher — SDL2 со своим рендерером.", "Giochi Launcher — SDL2 اپنے رینڈرر کے ساتھ۔"]),
    ("about.2", ["Interface designed for a gamepad; touch as an extra.", "界面为手柄设计，触屏为辅助。", "इंटरफ़ेस गेमपैड के लिए; स्पर्श अतिरिक्त है।", "Interfaz pensada para mando; el toque es extra.", "Interface pensée pour la manette ; le tactile est un plus.", "الواجهة مصممة لذراع التحكم، واللمس إضافة.", "ইন্টারফেস গেমপ্যাডের জন্য; স্পর্শ অতিরিক্ত।", "Interface desenhada para gamepad; toque como adicional.", "Интерфейс рассчитан на геймпад; касание — дополнение.", "انٹرفیس گیم پیڈ کے لیے؛ ٹچ اضافی ہے۔"]),
    ("about.3", ["Single state, reducer, focus by zone, overlays separate from the tab.", "单一状态、reducer、分区焦点，浮层与标签页分离。", "एकल स्टेट, रिड्यूसर, ज़ोन के अनुसार फ़ोकस, ओवरले टैब से अलग।", "Estado único, reducer, foco por zona, capas separadas de la pestaña.", "État unique, reducer, focus par zone, surcouches séparées de l'onglet.", "حالة واحدة، مخفّض، تركيز حسب المنطقة، وطبقات منفصلة عن التبويب.", "একক স্টেট, রিডিউসার, জোন অনুযায়ী ফোকাস, ওভারলে ট্যাব থেকে আলাদা।", "Estado único, reducer, foco por zona, overlays separados da aba.", "Одно состояние, редьюсер, фокус по зонам, оверлеи отдельно от вкладки.", "ایک حالت، ریڈیوسر، زون کے حساب سے فوکس، اوورلے ٹیب سے الگ۔"]),
    ("about.4", ["Where there is no sensor reading, the screen shows — instead of", "没有传感器读数时，屏幕显示 — 而不是", "जहाँ सेंसर रीडिंग नहीं है, स्क्रीन — दिखाती है, बजाय", "Donde no hay lectura de sensor, la pantalla muestra — en vez de", "Sans lecture de capteur, l'écran affiche — au lieu de", "حيث لا توجد قراءة من المستشعر، تعرض الشاشة — بدلًا من", "যেখানে সেন্সর রিডিং নেই, স্ক্রিন — দেখায়, বরং", "Onde não há leitura de sensor, a tela mostra — em vez de", "Где нет показаний датчика, экран показывает — вместо того чтобы", "جہاں سینسر ریڈنگ نہیں، اسکرین — دکھاتی ہے، بجائے"]),
    ("about.5", ["inventing a number.", "编造一个数字。", "संख्या गढ़ने के।", "inventar un número.", "d'inventer un nombre.", "اختراع رقم.", "সংখ্যা বানানোর।", "inventar um número.", "придумывать число.", "نمبر بنانے کے۔"]),

    // ── ajustes rápidos e energia ────────────────────────────
    ("quick.title", ["Quick settings", "快捷设置", "त्वरित सेटिंग्स", "Ajustes rápidos", "Réglages rapides", "إعدادات سريعة", "দ্রুত সেটিংস", "Ajustes rápidos", "Быстрые настройки", "فوری ترتیبات"]),
    ("quick.volume", ["Volume", "音量", "वॉल्यूम", "Volumen", "Volume", "الصوت", "ভলিউম", "Volume", "Громкость", "آواز"]),
    ("quick.brightness", ["Brightness", "亮度", "चमक", "Brillo", "Luminosité", "السطوع", "উজ্জ্বলতা", "Brilho", "Яркость", "روشنی"]),
    ("quick.hud", ["FPS HUD", "FPS 显示", "FPS HUD", "HUD de FPS", "HUD FPS", "عرض FPS", "FPS HUD", "HUD de FPS", "HUD FPS", "FPS HUD"]),
    ("power.title", ["Power options", "电源选项", "पावर विकल्प", "Opciones de energía", "Options d'alimentation", "خيارات الطاقة", "পাওয়ার অপশন", "Opções de energia", "Параметры питания", "پاور اختیارات"]),
    ("power.sub", ["What do you want to do?", "您想做什么？", "आप क्या करना चाहते हैं?", "¿Qué desea hacer?", "Que voulez-vous faire ?", "ماذا تريد أن تفعل؟", "আপনি কী করতে চান?", "O que deseja fazer?", "Что вы хотите сделать?", "آپ کیا کرنا چاہتے ہیں؟"]),
    ("power.suspend", ["Suspend", "休眠", "सस्पेंड", "Suspender", "Suspendre", "تعليق", "সাসপেন্ড", "Suspender", "Спящий режим", "معطل کریں"]),
    ("power.restart", ["Restart", "重启", "रीस्टार्ट", "Reiniciar", "Redémarrer", "إعادة التشغيل", "রিস্টার্ট", "Reiniciar", "Перезагрузка", "دوبارہ شروع"]),
    ("power.shutdown", ["Shut down", "关机", "शट डाउन", "Apagar", "Éteindre", "إيقاف التشغيل", "শাট ডাউন", "Desligar", "Выключить", "بند کریں"]),
    ("power.cancel", ["Cancel", "取消", "रद्द करें", "Cancelar", "Annuler", "إلغاء", "বাতিল", "Cancelar", "Отмена", "منسوخ کریں"]),

    // ── busca ────────────────────────────────────────────────
    ("search.placeholder", ["Search game...", "搜索游戏…", "गेम खोजें…", "Buscar juego...", "Rechercher un jeu...", "ابحث عن لعبة...", "গেম খুঁজুন...", "Buscar jogo...", "Поиск игры...", "گیم تلاش کریں..."]),
    ("search.empty", ["Type to search...", "输入以搜索…", "खोजने के लिए लिखें…", "Escriba para buscar...", "Saisissez pour rechercher...", "اكتب للبحث...", "খুঁজতে লিখুন...", "Digite para buscar...", "Введите для поиска...", "تلاش کے لیے لکھیں..."]),
    ("search.results", ["Results ({})", "结果 ({})", "परिणाम ({})", "Resultados ({})", "Résultats ({})", "النتائج ({})", "ফলাফল ({})", "Resultados ({})", "Результаты ({})", "نتائج ({})"]),
    ("search.space", ["SPC", "空格", "स्पेस", "ESP", "ESP", "مسافة", "স্পেস", "ESP", "ПРОБЕЛ", "اسپیس"]),

    // ── ficha do jogo ────────────────────────────────────────
    ("detail.year", ["YEAR", "年份", "वर्ष", "AÑO", "ANNÉE", "السنة", "বছর", "ANO", "ГОД", "سال"]),
    ("detail.hours", ["HOURS", "小时", "घंटे", "HORAS", "HEURES", "الساعات", "ঘণ্টা", "HORAS", "ЧАСЫ", "گھنٹے"]),
    ("detail.last", ["LAST PLAYED", "最近游玩", "अंतिम बार", "ÚLTIMA VEZ", "DERNIÈRE FOIS", "آخر مرة", "সর্বশেষ", "ÚLTIMA VEZ", "ПОСЛЕДНИЙ РАЗ", "آخری بار"]),
    ("detail.favorite", ["FAVORITE", "收藏", "पसंदीदा", "FAVORITO", "FAVORI", "المفضلة", "প্রিয়", "FAVORITO", "ИЗБРАННОЕ", "پسندیدہ"]),
    ("detail.yes", ["Yes", "是", "हाँ", "Sí", "Oui", "نعم", "হ্যাঁ", "Sim", "Да", "ہاں"]),
    ("detail.favorite_add", ["Favorite", "收藏", "पसंदीदा बनाएँ", "Favorito", "Favori", "إضافة للمفضلة", "প্রিয় করুন", "Favoritar", "В избранное", "پسندیدہ بنائیں"]),
    ("detail.favorite_remove", ["Favorited", "已收藏", "पसंदीदा", "Favoritado", "Favori ajouté", "في المفضلة", "প্রিয় করা", "Favoritado", "В избранном", "پسندیدہ"]),
    ("detail.options", ["Options", "选项", "विकल्प", "Opciones", "Options", "خيارات", "অপশন", "Opções", "Параметры", "اختیارات"]),
    ("game.never_played", ["never played", "从未游玩", "कभी नहीं खेला", "nunca jugado", "jamais joué", "لم تُلعب بعد", "কখনো খেলা হয়নি", "nunca jogado", "ещё не играли", "کبھی نہیں کھیلا"]),

    // ── Wi-Fi ────────────────────────────────────────────────
    ("wifi.connected", ["connected", "已连接", "कनेक्टेड", "conectada", "connecté", "متصلة", "সংযুক্ত", "conectada", "подключено", "منسلک"]),
    ("wifi.saved", ["saved", "已保存", "सहेजा", "guardada", "enregistré", "محفوظة", "সংরক্ষিত", "salva", "сохранено", "محفوظ"]),
    ("wifi.open", ["open", "开放", "खुला", "abierta", "ouvert", "مفتوحة", "খোলা", "aberta", "открытая", "کھلا"]),
    ("wifi.no_radio.footer", ["this device has no Wi-Fi", "此设备没有 Wi-Fi", "इस डिवाइस में Wi-Fi नहीं है", "este dispositivo no tiene Wi-Fi", "cet appareil n'a pas de Wi-Fi", "هذا الجهاز بلا واي فاي", "এই ডিভাইসে Wi-Fi নেই", "este aparelho não tem Wi-Fi", "в этом устройстве нет Wi-Fi", "اس ڈیوائس میں وائی فائی نہیں ہے"]),
    ("wifi.no_radio.empty", ["No Wi-Fi radio on this device", "此设备没有 Wi-Fi 模块", "इस डिवाइस में Wi-Fi रेडियो नहीं है", "Sin radio Wi-Fi en este dispositivo", "Aucune radio Wi-Fi sur cet appareil", "لا يوجد راديو واي فاي في هذا الجهاز", "এই ডিভাইসে Wi-Fi রেডিও নেই", "Sem rádio Wi-Fi neste aparelho", "В этом устройстве нет Wi-Fi", "اس ڈیوائس میں وائی فائی ریڈیو نہیں ہے"]),
    ("wifi.scanning", ["scanning for networks…", "正在搜索网络…", "नेटवर्क खोज रहे हैं…", "buscando redes…", "recherche de réseaux…", "جارٍ البحث عن شبكات…", "নেটওয়ার্ক খোঁজা হচ্ছে…", "procurando redes…", "поиск сетей…", "نیٹ ورک تلاش ہو رہے ہیں…"]),
    ("wifi.none", ["no network found", "未找到网络", "कोई नेटवर्क नहीं मिला", "no se encontró ninguna red", "aucun réseau trouvé", "لم يتم العثور على شبكة", "কোনো নেটওয়ার্ক পাওয়া যায়নি", "nenhuma rede encontrada", "сети не найдены", "کوئی نیٹ ورک نہیں ملا"]),
    ("wifi.none.empty", ["None — A to scan", "无 — 按 A 搜索", "कोई नहीं — खोजने के लिए A", "Ninguna — A para buscar", "Aucun — A pour chercher", "لا شيء — A للبحث", "কিছু নেই — খুঁজতে A", "Nenhuma — A para procurar", "Нет — A для поиска", "کوئی نہیں — تلاش کے لیے A"]),
    ("wifi.found", ["{} network(s) · A connects", "{} 个网络 · A 连接", "{} नेटवर्क · A कनेक्ट करता है", "{} red(es) · A conecta", "{} réseau(x) · A connecte", "{} شبكة · A للاتصال", "{} নেটওয়ার্ক · A সংযোগ করে", "{} rede(s) · A conecta", "{} сет(ей) · A подключает", "{} نیٹ ورک · A جوڑتا ہے"]),
    ("wifi.scan_action", ["Scan networks", "搜索网络", "नेटवर्क खोजें", "Buscar redes", "Chercher des réseaux", "ابحث عن شبكات", "নেটওয়ার্ক খুঁজুন", "Procurar redes", "Искать сети", "نیٹ ورک تلاش کریں"]),
    ("internet.none", ["no internet — ports won't update", "无网络 — 移植游戏不会更新", "इंटरनेट नहीं — पोर्ट अपडेट नहीं होंगे", "sin internet — los ports no se actualizan", "pas d'internet — les ports ne se mettent pas à jour", "لا إنترنت — لن يتم تحديث المنافذ", "ইন্টারনেট নেই — পোর্ট আপডেট হবে না", "sem internet — os ports não atualizam", "нет интернета — порты не обновятся", "انٹرنیٹ نہیں — پورٹس اپ ڈیٹ نہیں ہوں گے"]),

    // ── Bluetooth ────────────────────────────────────────────
    ("bt.connected", ["connected", "已连接", "कनेक्टेड", "conectado", "connecté", "متصل", "সংযুক্ত", "conectado", "подключено", "منسلک"]),
    ("bt.paired", ["paired", "已配对", "पेयर किया", "emparejado", "appairé", "مقترن", "পেয়ার করা", "pareado", "сопряжено", "پیئر شدہ"]),
    ("bt.no_radio.footer", ["this device has no Bluetooth", "此设备没有蓝牙", "इस डिवाइस में ब्लूटूथ नहीं है", "este dispositivo no tiene Bluetooth", "cet appareil n'a pas de Bluetooth", "هذا الجهاز بلا بلوتوث", "এই ডিভাইসে ব্লুটুথ নেই", "este aparelho não tem Bluetooth", "в этом устройстве нет Bluetooth", "اس ڈیوائس میں بلوٹوتھ نہیں ہے"]),
    ("bt.no_radio.empty", ["No Bluetooth radio on this device", "此设备没有蓝牙模块", "इस डिवाइस में ब्लूटूथ रेडियो नहीं है", "Sin radio Bluetooth en este dispositivo", "Aucune radio Bluetooth sur cet appareil", "لا يوجد راديو بلوتوث في هذا الجهاز", "এই ডিভাইসে ব্লুটুথ রেডিও নেই", "Sem rádio Bluetooth neste aparelho", "В этом устройстве нет Bluetooth", "اس ڈیوائس میں بلوٹوتھ ریڈیو نہیں ہے"]),
    ("bt.scanning", ["scanning for devices…", "正在搜索设备…", "डिवाइस खोज रहे हैं…", "buscando dispositivos…", "recherche d'appareils…", "جارٍ البحث عن أجهزة…", "ডিভাইস খোঁজা হচ্ছে…", "procurando aparelhos…", "поиск устройств…", "ڈیوائس تلاش ہو رہی ہیں…"]),
    ("bt.none", ["no device", "没有设备", "कोई डिवाइस नहीं", "ningún dispositivo", "aucun appareil", "لا يوجد جهاز", "কোনো ডিভাইস নেই", "nenhum aparelho", "нет устройств", "کوئی ڈیوائس نہیں"]),
    ("bt.none.empty", ["None — A to scan", "无 — 按 A 搜索", "कोई नहीं — खोजने के लिए A", "Ninguno — A para buscar", "Aucun — A pour chercher", "لا شيء — A للبحث", "কিছু নেই — খুঁজতে A", "Nenhum — A para procurar", "Нет — A для поиска", "کوئی نہیں — تلاش کے لیے A"]),
    ("bt.found", ["{} device(s) · A pairs", "{} 个设备 · A 配对", "{} डिवाइस · A पेयर करता है", "{} dispositivo(s) · A empareja", "{} appareil(s) · A appaire", "{} جهاز · A للإقران", "{} ডিভাইস · A পেয়ার করে", "{} aparelho(s) · A pareia", "{} устройств · A сопрягает", "{} ڈیوائس · A پیئر کرتا ہے"]),
    ("bt.scan_action", ["Scan devices", "搜索设备", "डिवाइस खोजें", "Buscar dispositivos", "Chercher des appareils", "ابحث عن أجهزة", "ডিভাইস খুঁজুন", "Procurar aparelhos", "Искать устройства", "ڈیوائس تلاش کریں"]),

    ("scan.again", ["Scan again", "重新搜索", "फिर खोजें", "Buscar de nuevo", "Chercher encore", "ابحث مرة أخرى", "আবার খুঁজুন", "Procurar de novo", "Искать снова", "دوبارہ تلاش کریں"]),
    ("scanning.short", ["Scanning…", "搜索中…", "खोज रहे हैं…", "Buscando…", "Recherche…", "جارٍ البحث…", "খোঁজা হচ্ছে…", "Procurando…", "Поиск…", "تلاش جاری…"]),
    ("error.prefix", ["error: {}", "错误：{}", "त्रुटि: {}", "error: {}", "erreur : {}", "خطأ: {}", "ত্রুটি: {}", "erro: {}", "ошибка: {}", "خرابی: {}"]),

    // ── senha do Wi-Fi ───────────────────────────────────────
    ("password.title", ["Password for {}", "{} 的密码", "{} का पासवर्ड", "Contraseña de {}", "Mot de passe de {}", "كلمة سر {}", "{} এর পাসওয়ার্ড", "Senha de {}", "Пароль для {}", "{} کا پاس ورڈ"]),
    ("password.connect", ["Connect", "连接", "कनेक्ट करें", "Conectar", "Connecter", "اتصال", "সংযোগ", "Conectar", "Подключить", "جڑیں"]),
    ("password.connect_empty", ["Connect (type the password)", "连接（请输入密码）", "कनेक्ट करें (पासवर्ड लिखें)", "Conectar (escriba la contraseña)", "Connecter (saisissez le mot de passe)", "اتصال (اكتب كلمة السر)", "সংযোগ (পাসওয়ার্ড লিখুন)", "Conectar (digite a senha)", "Подключить (введите пароль)", "جڑیں (پاس ورڈ لکھیں)"]),

    // ── telas de estado ──────────────────────────────────────
    ("screen.sleep", ["Touch or press any button to wake.", "触摸或按任意键唤醒。", "जगाने के लिए स्पर्श करें या कोई बटन दबाएँ।", "Toque o pulse cualquier botón para despertar.", "Touchez ou appuyez sur un bouton pour réveiller.", "المس أو اضغط أي زر للإيقاظ.", "জাগাতে স্পর্শ করুন বা যেকোনো বোতাম চাপুন।", "Toque ou pressione qualquer botão para acordar.", "Коснитесь или нажмите любую кнопку.", "جگانے کے لیے چھوئیں یا کوئی بٹن دبائیں۔"]),
    ("screen.off", ["System is off.", "系统已关机。", "सिस्टम बंद है।", "Sistema apagado.", "Système éteint.", "النظام مغلق.", "সিস্টেম বন্ধ।", "Sistema desligado.", "Система выключена.", "سسٹم بند ہے۔"]),
    ("screen.off.restart", ["Press A to restart.", "按 A 重新启动。", "रीस्टार्ट के लिए A दबाएँ।", "Pulse A para reiniciar.", "Appuyez sur A pour redémarrer.", "اضغط A لإعادة التشغيل.", "রিস্টার্ট করতে A চাপুন।", "Pressione A para reiniciar.", "Нажмите A для перезагрузки.", "دوبارہ شروع کرنے کے لیے A دبائیں۔"]),
    ("screen.reboot", ["Restarting...", "正在重启…", "रीस्टार्ट हो रहा है…", "Reiniciando...", "Redémarrage...", "جارٍ إعادة التشغيل...", "রিস্টার্ট হচ্ছে...", "Reiniciando...", "Перезагрузка...", "دوبارہ شروع ہو رہا ہے..."]),
    ("power.fail.title", ["Could not power off the device", "无法关闭设备", "डिवाइस बंद नहीं हो सका", "No se pudo apagar el dispositivo", "Impossible d'éteindre l'appareil", "تعذّر إيقاف الجهاز", "ডিভাইস বন্ধ করা যায়নি", "Não foi possível desligar o aparelho", "Не удалось выключить устройство", "ڈیوائس بند نہیں ہو سکی"]),
    ("power.fail.hold", ["Hold the power button for 8 s to force it.", "长按电源键 8 秒强制关机。", "ज़बरदस्ती के लिए पावर बटन 8 सेकंड दबाए रखें।", "Mantenga el botón de energía 8 s para forzar.", "Maintenez le bouton d'alimentation 8 s pour forcer.", "اضغط زر الطاقة 8 ثوانٍ للإجبار.", "জোর করতে পাওয়ার বোতাম ৮ সেকেন্ড চেপে ধরুন।", "Segure o botão de energia por 8 s para forçar.", "Удерживайте кнопку питания 8 с.", "زبردستی کے لیے پاور بٹن 8 سیکنڈ دبائے رکھیں۔"]),
    ("power.fail.ok", ["When it works, the system turns off with the backlight off.", "正常时，系统关机并关闭背光。", "काम करने पर सिस्टम बैकलाइट बंद करके बंद हो जाता है।", "Cuando funciona, el sistema se apaga con la retroiluminación apagada.", "Quand cela marche, le système s'éteint rétroéclairage éteint.", "عندما يعمل، يُطفأ النظام مع إطفاء الإضاءة الخلفية.", "কাজ করলে সিস্টেম ব্যাকলাইট বন্ধ করে শাটডাউন হয়।", "Quando funciona, o sistema desliga com o brilho apagado.", "Когда работает, система выключается с погасшей подсветкой.", "جب کام کرتا ہے، سسٹم بیک لائٹ بند کر کے بند ہوتا ہے۔"]),

    // ── mensagens curtas (toast) ─────────────────────────────
    ("toast.connected", ["Connected", "已连接", "कनेक्ट हो गया", "Conectado", "Connecté", "تم الاتصال", "সংযুক্ত হয়েছে", "Conectado", "Подключено", "منسلک ہو گیا"]),
    ("toast.connecting", ["Connecting to {}...", "正在连接 {}…", "{} से कनेक्ट हो रहे हैं…", "Conectando a {}...", "Connexion à {}...", "جارٍ الاتصال بـ {}...", "{} এ সংযোগ হচ্ছে...", "Conectando a {}...", "Подключение к {}...", "{} سے جڑ رہے ہیں..."]),
    ("toast.not_saved", ["Connected to {} — the network was not saved: it will ask for the password again", "已连接 {} — 网络未保存：下次需要重新输入密码", "{} से कनेक्ट — नेटवर्क सहेजा नहीं गया: फिर पासवर्ड माँगेगा", "Conectado a {} — la red no se guardó: pedirá la contraseña otra vez", "Connecté à {} — réseau non enregistré : le mot de passe sera redemandé", "تم الاتصال بـ {} — لم تُحفظ الشبكة: سيطلب كلمة السر مجددًا", "{} এ সংযুক্ত — নেটওয়ার্ক সংরক্ষিত হয়নি: আবার পাসওয়ার্ড চাইবে", "Conectado a {} — a rede não foi salva: vai pedir a senha de novo", "Подключено к {} — сеть не сохранена: пароль спросят снова", "{} سے منسلک — نیٹ ورک محفوظ نہیں ہوا: دوبارہ پاس ورڈ مانگے گا"]),
    ("toast.paired", ["Paired", "已配对", "पेयर हो गया", "Emparejado", "Appairé", "تم الإقران", "পেয়ার হয়েছে", "Pareado", "Сопряжено", "پیئر ہو گیا"]),
    ("toast.opening", ["Opening {}...", "正在打开 {}…", "{} खोल रहे हैं…", "Abriendo {}...", "Ouverture de {}...", "جارٍ فتح {}...", "{} খোলা হচ্ছে...", "Abrindo {}...", "Открываем {}...", "{} کھل رہا ہے..."]),
    ("toast.starting", ["Starting {}...", "正在启动 {}…", "{} शुरू हो रहा है…", "Iniciando {}...", "Lancement de {}...", "جارٍ تشغيل {}...", "{} চালু হচ্ছে...", "Iniciando {}...", "Запускаем {}...", "{} شروع ہو رہا ہے..."]),
    ("toast.volume", ["Volume: {}% — use ← →", "音量：{}% — 使用 ← →", "वॉल्यूम: {}% — ← → से बदलें", "Volumen: {}% — use ← →", "Volume : {}% — utilisez ← →", "الصوت: {}% — استخدم ← →", "ভলিউম: {}% — ← → ব্যবহার করুন", "Volume: {}% — use ← →", "Громкость: {}% — используйте ← →", "آواز: {}% — ← → استعمال کریں"]),
    ("toast.theme_single", ["Single theme for now", "目前只有一个主题", "अभी एक ही थीम है", "Un solo tema por ahora", "Un seul thème pour l'instant", "سمة واحدة حاليًا", "এখন একটিই থিম", "Tema único por enquanto", "Пока одна тема", "ابھی ایک ہی تھیم ہے"]),
    ("toast.scale_follows", ["The scale follows the panel", "缩放跟随屏幕", "स्केल पैनल के अनुसार है", "La escala sigue al panel", "L'échelle suit l'écran", "المقياس يتبع الشاشة", "স্কেল প্যানেল অনুযায়ী", "A escala acompanha o painel", "Масштаб следует за экраном", "پیمانہ پینل کے مطابق ہے"]),
    ("toast.language", ["Language: {}", "语言：{}", "भाषा: {}", "Idioma: {}", "Langue : {}", "اللغة: {}", "ভাষা: {}", "Idioma: {}", "Язык: {}", "زبان: {}"]),
    ("toast.use_arrows", ["Use ← → to adjust", "使用 ← → 调整", "समायोजित करने के लिए ← →", "Use ← → para ajustar", "Utilisez ← → pour régler", "استخدم ← → للضبط", "সমন্বয় করতে ← → ব্যবহার করুন", "Use ← → para ajustar", "Используйте ← → для изменения", "ایڈجسٹ کرنے کے لیے ← → استعمال کریں"]),
    ("toast.game_options", ["Game options", "游戏选项", "गेम विकल्प", "Opciones del juego", "Options du jeu", "خيارات اللعبة", "গেমের অপশন", "Opções do jogo", "Параметры игры", "گیم کے اختیارات"]),

    // ── boas-vindas ──────────────────────────────────────────
    ("welcome.title", ["Welcome to Giochi", "欢迎使用 Giochi", "Giochi में आपका स्वागत है", "Bienvenido a Giochi", "Bienvenue dans Giochi", "مرحبًا بك في Giochi", "Giochi-তে স্বাগতম", "Bem-vindo ao Giochi", "Добро пожаловать в Giochi", "Giochi میں خوش آمدید"]),
    ("welcome.lede", ["Choose your language. You can change it later in Settings › Appearance.", "选择您的语言。之后可在“设置 › 外观”中更改。", "अपनी भाषा चुनें। इसे बाद में सेटिंग्स › रूप में बदल सकते हैं।", "Elija su idioma. Puede cambiarlo luego en Ajustes › Apariencia.", "Choisissez votre langue. Modifiable ensuite dans Réglages › Apparence.", "اختر لغتك. يمكنك تغييرها لاحقًا في الإعدادات › المظهر.", "আপনার ভাষা বেছে নিন। পরে সেটিংস › চেহারায় বদলাতে পারবেন।", "Escolha o seu idioma. Pode mudá-lo depois em Config › Aparência.", "Выберите язык. Позже его можно сменить в Настройки › Оформление.", "اپنی زبان منتخب کریں۔ بعد میں ترتیبات › ظاہری شکل میں بدل سکتے ہیں۔"]),
    ("welcome.confirm", ["Continue", "继续", "जारी रखें", "Continuar", "Continuer", "متابعة", "চালিয়ে যান", "Continuar", "Продолжить", "جاری رکھیں"]),
    ("welcome.english_default", ["Starts in English", "以英语开始", "अंग्रेज़ी में शुरू", "Empieza en inglés", "Démarre en anglais", "يبدأ بالإنجليزية", "ইংরেজিতে শুরু", "Começa em inglês", "Начинается на английском", "انگریزی میں شروع"]),

    // ── carrossel da Home e driver de vídeo ─────────────────
    ("set.carousel", ["Carousel", "轮播", "कैरोसेल", "Carrusel", "Carrousel", "الدوّار", "ক্যারোসেল", "Carrossel", "Карусель", "کیروسل"]),
    ("carousel.recent", ["Last opened", "最近打开", "हाल के", "Recientes", "Récents", "الأحدث", "সাম্প্রতিক", "Recentes", "Недавние", "حالیہ"]),
    ("carousel.most_played", ["Most played", "最常游玩", "सबसे अधिक खेले", "Más jugados", "Les plus joués", "الأكثر لعبًا", "সর্বাধিক খেলা", "Mais jogados", "Чаще всего", "زیادہ کھیلے گئے"]),
    ("set.video_driver", ["Video driver", "视频驱动", "वीडियो ड्राइवर", "Controlador de video", "Pilote vidéo", "برنامج تشغيل الفيديو", "ভিডিও ড্রাইভার", "Driver de vídeo", "Видеодрайвер", "ویڈیو ڈرائیور"]),
    ("driver.panfrost", ["Panfrost", "Panfrost", "Panfrost", "Panfrost", "Panfrost", "Panfrost", "Panfrost", "Panfrost", "Panfrost", "Panfrost"]),
    ("driver.libmali", ["libmali (experimental)", "libmali（实验性）", "libmali (प्रयोगात्मक)", "libmali (experimental)", "libmali (expérimental)", "libmali (تجريبي)", "libmali (পরীক্ষামূলক)", "libmali (experimental)", "libmali (экспериментальный)", "libmali (تجرباتی)"]),
    ("restart.title", ["Restart required", "需要重启", "पुनः आरंभ आवश्यक", "Es necesario reiniciar", "Redémarrage requis", "يلزم إعادة التشغيل", "পুনরায় চালু প্রয়োজন", "Reinício necessário", "Требуется перезапуск", "دوبارہ آغاز درکار ہے"]),
    ("restart.body", ["Video driver changed to {}. Restart the console to apply.", "视频驱动已改为 {}。重启主机以应用。", "वीडियो ड्राइवर {} पर बदल गया। लागू करने के लिए कंसोल पुनः आरंभ करें।", "El controlador de video cambió a {}. Reinicie la consola para aplicar.", "Le pilote vidéo est passé à {}. Redémarrez la console pour appliquer.", "تم تغيير برنامج تشغيل الفيديو إلى {}. أعد تشغيل الجهاز للتطبيق.", "ভিডিও ড্রাইভার {} এ পরিবর্তিত হয়েছে। প্রয়োগ করতে কনসোল পুনরায় চালু করুন।", "O driver de vídeo mudou para {}. Reinicie o console para aplicar.", "Видеодрайвер изменён на {}. Перезапустите консоль, чтобы применить.", "ویڈیو ڈرائیور {} میں بدل گیا۔ لاگو کرنے کے لیے کنسول دوبارہ شروع کریں۔"]),
    ("restart.ok", ["OK", "确定", "ठीक है", "Aceptar", "OK", "حسنًا", "ঠিক আছে", "OK", "ОК", "ٹھیک ہے"]),

    // ── modo USB ─────────────────────────────────────────────
    ("set.usb_mode", ["USB mode", "USB 模式", "USB मोड", "Modo USB", "Mode USB", "وضع USB", "USB মোড", "Modo USB", "Режим USB", "USB موڈ"]),
    ("usb.rndis", ["Device (RNDIS)", "设备 (RNDIS)", "डिवाइस (RNDIS)", "Dispositivo (RNDIS)", "Appareil (RNDIS)", "جهاز (RNDIS)", "ডিভাইস (RNDIS)", "Dispositivo (RNDIS)", "Устройство (RNDIS)", "ڈیوائس (RNDIS)"]),
    ("usb.ecm", ["Device (ECM)", "设备 (ECM)", "डिवाइस (ECM)", "Dispositivo (ECM)", "Appareil (ECM)", "جهاز (ECM)", "ডিভাইস (ECM)", "Dispositivo (ECM)", "Устройство (ECM)", "ڈیوائس (ECM)"]),
    ("usb.host", ["Host (OTG)", "主机 (OTG)", "होस्ट (OTG)", "Anfitrión (OTG)", "Hôte (OTG)", "مضيف (OTG)", "হোস্ট (OTG)", "Host (OTG)", "Хост (OTG)", "ہوسٹ (OTG)"]),
    ("usb.mass_storage", ["Mass storage", "大容量存储", "मास स्टोरेज", "Almacenamiento", "Stockage de masse", "تخزين جماعي", "ভর সঞ্চয়", "Armazenamento", "Накопитель", "بڑا ذخیرہ"]),
    ("usb.off", ["Off", "关闭", "बंद", "Apagado", "Désactivé", "إيقاف", "বন্ধ", "Desligado", "Выкл.", "بند"]),
    ("toast.usb_mode", ["USB mode: {}", "USB 模式：{}", "USB मोड: {}", "Modo USB: {}", "Mode USB : {}", "وضع USB: {}", "USB মোড: {}", "Modo USB: {}", "Режим USB: {}", "USB موڈ: {}"]),
    ("toast.usb_error", ["USB mode failed: {}", "USB 模式失败：{}", "USB मोड विफल: {}", "Falló el modo USB: {}", "Échec du mode USB : {}", "فشل وضع USB: {}", "USB মোড ব্যর্থ: {}", "Modo USB falhou: {}", "Ошибка режима USB: {}", "USB موڈ ناکام: {}"]),
    ("toast.driver_unavailable", ["Driver {} is not in this image — the system build chooses the GPU driver", "此镜像中没有驱动 {} — GPU 驱动由系统构建选择", "इस इमेज में {} ड्राइवर नहीं है — GPU ड्राइवर सिस्टम बिल्ड चुनता है", "El controlador {} no está en esta imagen — el build del sistema elige el controlador de GPU", "Le pilote {} n'est pas dans cette image — le build du système choisit le pilote GPU", "برنامج التشغيل {} غير موجود في هذه الصورة — بناء النظام يختار برنامج تشغيل GPU", "এই ইমেজে {} ড্রাইভার নেই — সিস্টেম বিল্ড GPU ড্রাইভার বেছে নেয়", "O driver {} não está nesta imagem — o build do sistema escolhe o driver de GPU", "Драйвера {} нет в этом образе — драйвер GPU выбирается при сборке системы", "اس امیج میں {} ڈرائیور نہیں ہے — GPU ڈرائیور سسٹم بلڈ منتخب کرتا ہے"]),

    // ── atualização do sistema (OTA) ─────────────────────────
    ("set.update", ["System update", "系统更新", "सिस्टम अपडेट", "Actualización del sistema", "Mise à jour système", "تحديث النظام", "সিস্টেম আপডেট", "Atualização do sistema", "Обновление системы", "سسٹم اپ ڈیٹ"]),
    ("update.check", ["Check for updates", "检查更新", "अपडेट जाँचें", "Buscar actualizaciones", "Vérifier les mises à jour", "التحقق من التحديثات", "আপডেট দেখুন", "Verificar atualização", "Проверить обновления", "اپ ڈیٹ چیک کریں"]),
    ("update.checking", ["Checking…", "正在检查…", "जाँच हो रही है…", "Comprobando…", "Vérification…", "جارٍ التحقق…", "যাচাই হচ্ছে…", "Verificando…", "Проверка…", "چیک ہو رہا ہے…"]),
    ("update.downloading", ["Downloading…", "正在下载…", "डाउनलोड हो रहा है…", "Descargando…", "Téléchargement…", "جارٍ التنزيل…", "ডাউনলোড হচ্ছে…", "Baixando…", "Загрузка…", "ڈاؤن لوڈ ہو رہا ہے…"]),
    ("update.applying", ["Installing update…", "正在安装更新…", "अपडेट स्थापित हो रहा है…", "Instalando actualización…", "Installation de la mise à jour…", "جارٍ تثبيت التحديث…", "আপডেট ইনস্টল হচ্ছে…", "Instalando atualização…", "Установка обновления…", "اپ ڈیٹ انسٹال ہو رہا ہے…"]),
    ("update.up_to_date", ["Up to date", "已是最新", "अद्यतित है", "Actualizado", "À jour", "محدّث", "হালনাগাদ", "Em dia", "Актуально", "تیار"]),
    ("update.available", ["Update {}", "更新 {}", "अपडेट {}", "Actualizar a {}", "Mettre à jour {}", "تحديث إلى {}", "আপডেট {}", "Atualizar para {}", "Обновить до {}", "اپ ڈیٹ {}"]),
    ("update.unavailable", ["Not available on this image", "此镜像不可用", "इस इमेज में उपलब्ध नहीं", "No disponible en esta imagen", "Indisponible sur cette image", "غير متوفر في هذه الصورة", "এই ইমেজে উপলব্ধ নয়", "Indisponível nesta imagem", "Недоступно в этом образе", "اس امیج میں دستیاب نہیں"]),
    ("update.title", ["Install update {}", "安装更新 {}", "अपडेट {} स्थापित करें", "Instalar actualización {}", "Installer la mise à jour {}", "تثبيت التحديث {}", "আপডেট {} ইনস্টল করুন", "Instalar atualização {}", "Установить обновление {}", "اپ ڈیٹ {} انسٹال کریں"]),
    ("update.body", ["The console will write the new image and restart. Games and settings in /user are kept.", "主机将写入新镜像并重启。/user 中的游戏和设置会保留。", "कंसोल नई इमेज लिखकर पुनः आरंभ होगा। /user के गेम और सेटिंग्स सुरक्षित रहते हैं।", "La consola escribirá la nueva imagen y se reiniciará. Los juegos y ajustes en /user se conservan.", "La console écrira la nouvelle image et redémarrera. Les jeux et réglages dans /user sont conservés.", "ستكتب المنصة الصورة الجديدة ثم تعيد التشغيل. تُحفظ الألعاب والإعدادات في /user.", "কনসোল নতুন ইমেজ লিখে রিস্টার্ট হবে। /user-এর গেম ও সেটিংস সংরক্ষিত থাকে।", "O console grava a imagem nova e reinicia. Jogos e ajustes em /user são preservados.", "Консоль запишет новый образ и перезапустится. Игры и настройки в /user сохраняются.", "کنسول نئی امیج لکھ کر دوبارہ شروع ہوگا۔ /user کے گیمز اور ترتیبات محفوظ رہتے ہیں۔"]),
    ("update.confirm", ["Install", "安装", "स्थापित करें", "Instalar", "Installer", "تثبيت", "ইনস্টল", "Instalar", "Установить", "انسٹال کریں"]),
    ("update.no_network", ["No internet to check for updates", "无网络，无法检查更新", "अपडेट जाँचने के लिए इंटरनेट नहीं है", "Sin internet para buscar actualizaciones", "Pas d'internet pour vérifier les mises à jour", "لا يوجد إنترنت للتحقق من التحديثات", "আপডেট দেখতে ইন্টারনেট নেই", "Sem internet para verificar atualização", "Нет интернета для проверки обновлений", "اپ ڈیٹ چیک کرنے کے لیے انٹرنیٹ نہیں ہے"]),
    ("update.no_clock", ["Clock is wrong — HTTPS would fail. Connect the network to fix the time.", "时钟错误 — HTTPS 会失败。请连接网络以校准时间。", "घड़ी गलत है — HTTPS विफल होगा। समय ठीक करने के लिए नेटवर्क जोड़ें।", "El reloj está mal — HTTPS fallaría. Conecte la red para fijar la hora.", "L'horloge est fausse — HTTPS échouerait. Connectez le réseau pour régler l'heure.", "الساعة خاطئة — سيفشل HTTPS. اتصل بالشبكة لضبط الوقت.", "ঘড়ি ভুল — HTTPS ব্যর্থ হবে। সময় ঠিক করতে নেটওয়ার্ক যুক্ত করুন।", "Relógio errado — o HTTPS falharia. Conecte a rede para acertar a hora.", "Неверные часы — HTTPS не сработает. Подключите сеть, чтобы выставить время.", "گھڑی غلط ہے — HTTPS ناکام ہوگا۔ وقت درست کرنے کے لیے نیٹ ورک جوڑیں۔"]),
    ("toast.update_none", ["System is up to date", "系统已是最新", "सिस्टम अद्यतित है", "El sistema está actualizado", "Le système est à jour", "النظام محدّث", "সিস্টেম হালনাগাদ আছে", "O sistema está em dia", "Система обновлена", "سسٹم تیار ہے"]),
    ("toast.update_error", ["Update failed: {}", "更新失败：{}", "अपडेट विफल: {}", "Falló la actualización: {}", "Échec de la mise à jour : {}", "فشل التحديث: {}", "আপডেট ব্যর্থ: {}", "Falhou a atualização: {}", "Ошибка обновления: {}", "اپ ڈیٹ ناکام: {}"]),
    ("toast.update_restarting", ["Update written. Restarting…", "更新已写入，正在重启…", "अपडेट लिखा गया। पुनः आरंभ हो रहा है…", "Actualización grabada. Reiniciando…", "Mise à jour écrite. Redémarrage…", "كُتب التحديث. جارٍ إعادة التشغيل…", "আপডেট লেখা হয়েছে। রিস্টার্ট হচ্ছে…", "Atualização gravada. Reiniciando…", "Обновление записано. Перезапуск…", "اپ ڈیٹ لکھ دیا گیا۔ دوبارہ شروع ہو رہا ہے…"]),
];
