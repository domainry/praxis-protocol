# v2 compatibility baseline

这里保存当前 v2 协议的兼容性基线。`check-compatibility` 使用它判断当前 Schema 是否删除或改变既有 wire contract。

当前产品尚未上线，v2 仍是唯一开发契约；破坏性收敛直接同步这里的基线，不保留旧字段、双写或迁移逻辑。第一次对外发布并冻结兼容承诺后，破坏性修改才新建下一主版本，不能覆盖已发布基线。

