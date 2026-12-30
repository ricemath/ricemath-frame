<?php

declare(strict_types=1);

foreach (['FrameException.php', 'Models.php', 'Library.php', 'Frame.php'] as $file) {
    require_once __DIR__ . '/' . $file;
}
