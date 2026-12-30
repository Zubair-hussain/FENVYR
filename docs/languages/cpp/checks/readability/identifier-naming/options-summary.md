# readability-identifier-naming: Options summary

The available options are summarized below:

**General options**

- [`AggressiveDependentMemberLookup`](#readability-identifier-naming-aggressive-dependent-member-lookup)
- [`AllowTrailingUnderscore`](#readability-identifier-naming-allow-trailing-underscore)
- [`CheckAnonFieldInParent`](#readability-identifier-naming-check-anon-field-in-parent)
- [`GetConfigPerFile`](#readability-identifier-naming-get-config-per-file)
- [`IgnoreMainLikeFunctions`](#readability-identifier-naming-ignore-main-like-functions)
- [`TypedefInheritAnonTagConfig`](#readability-identifier-naming-typedef-inherit-anon-tag-config)

**Specific options**

- [`DefaultCase`](#readability-identifier-naming-default-case), [`DefaultPrefix`](#readability-identifier-naming-default-prefix),
  [`DefaultSuffix`](#readability-identifier-naming-default-suffix), [`DefaultIgnoredRegexp`](#readability-identifier-naming-default-ignored-regexp),
  [`DefaultHungarianPrefix`](#readability-identifier-naming-default-hungarian-prefix)
- [`AbstractClassCase`](#readability-identifier-naming-abstract-class-case), [`AbstractClassPrefix`](#readability-identifier-naming-abstract-class-prefix),
  [`AbstractClassSuffix`](#readability-identifier-naming-abstract-class-suffix), [`AbstractClassIgnoredRegexp`](#readability-identifier-naming-abstract-class-ignored-regexp),
  [`AbstractClassHungarianPrefix`](#readability-identifier-naming-abstract-class-hungarian-prefix)
- [`ClassCase`](#readability-identifier-naming-class-case), [`ClassPrefix`](#readability-identifier-naming-class-prefix), [`ClassSuffix`](#readability-identifier-naming-class-suffix),
  [`ClassIgnoredRegexp`](#readability-identifier-naming-class-ignored-regexp), [`ClassHungarianPrefix`](#readability-identifier-naming-class-hungarian-prefix)
- [`ClassConstexprCase`](#readability-identifier-naming-class-constexpr-case), [`ClassConstexprPrefix`](#readability-identifier-naming-class-constexpr-prefix),
  [`ClassConstexprSuffix`](#readability-identifier-naming-class-constexpr-suffix), [`ClassConstexprIgnoredRegexp`](#readability-identifier-naming-class-constexpr-ignored-regexp),
  [`ClassConstexprHungarianPrefix`](#readability-identifier-naming-class-constexpr-hungarian-prefix)
- [`ClassConstantCase`](#readability-identifier-naming-class-constant-case), [`ClassConstantPrefix`](#readability-identifier-naming-class-constant-prefix),
  [`ClassConstantSuffix`](#readability-identifier-naming-class-constant-suffix), [`ClassConstantIgnoredRegexp`](#readability-identifier-naming-class-constant-ignored-regexp),
  [`ClassConstantHungarianPrefix`](#readability-identifier-naming-class-constant-hungarian-prefix)
- [`ClassMemberCase`](#readability-identifier-naming-class-member-case), [`ClassMemberPrefix`](#readability-identifier-naming-class-member-prefix),
  [`ClassMemberSuffix`](#readability-identifier-naming-class-member-suffix), [`ClassMemberIgnoredRegexp`](#readability-identifier-naming-class-member-ignored-regexp),
  [`ClassMemberHungarianPrefix`](#readability-identifier-naming-class-member-hungarian-prefix)
- [`ClassMethodCase`](#readability-identifier-naming-class-method-case), [`ClassMethodPrefix`](#readability-identifier-naming-class-method-prefix),
  [`ClassMethodSuffix`](#readability-identifier-naming-class-method-suffix), [`ClassMethodIgnoredRegexp`](#readability-identifier-naming-class-method-ignored-regexp)
- [`ConceptCase`](#readability-identifier-naming-concept-case), [`ConceptPrefix`](#readability-identifier-naming-concept-prefix), [`ConceptSuffix`](#readability-identifier-naming-concept-suffix),
  [`ConceptIgnoredRegexp`](#readability-identifier-naming-concept-ignored-regexp)
- [`ConstantCase`](#readability-identifier-naming-constant-case), [`ConstantPrefix`](#readability-identifier-naming-constant-prefix), [`ConstantSuffix`](#readability-identifier-naming-constant-suffix),
  [`ConstantIgnoredRegexp`](#readability-identifier-naming-constant-ignored-regexp), [`ConstantHungarianPrefix`](#readability-identifier-naming-constant-hungarian-prefix)
- [`ConstantMemberCase`](#readability-identifier-naming-constant-member-case), [`ConstantMemberPrefix`](#readability-identifier-naming-constant-member-prefix),
  [`ConstantMemberSuffix`](#readability-identifier-naming-constant-member-suffix), [`ConstantMemberIgnoredRegexp`](#readability-identifier-naming-constant-member-ignored-regexp),
  [`ConstantMemberHungarianPrefix`](#readability-identifier-naming-constant-member-hungarian-prefix)
- [`ConstantParameterCase`](#readability-identifier-naming-constant-parameter-case), [`ConstantParameterPrefix`](#readability-identifier-naming-constant-parameter-prefix),
  [`ConstantParameterSuffix`](#readability-identifier-naming-constant-parameter-suffix), [`ConstantParameterIgnoredRegexp`](#readability-identifier-naming-constant-parameter-ignored-regexp),
  [`ConstantParameterHungarianPrefix`](#readability-identifier-naming-constant-parameter-hungarian-prefix)
- [`ConstantPointerParameterCase`](#readability-identifier-naming-constant-pointer-parameter-case),
  [`ConstantPointerParameterPrefix`](#readability-identifier-naming-constant-pointer-parameter-prefix),
  [`ConstantPointerParameterSuffix`](#readability-identifier-naming-constant-pointer-parameter-suffix),
  [`ConstantPointerParameterIgnoredRegexp`](#readability-identifier-naming-constant-pointer-parameter-ignored-regexp),
  [`ConstantPointerParameterHungarianPrefix`](#readability-identifier-naming-constant-pointer-parameter-hungarian-prefix)
- [`ConstexprFunctionCase`](#readability-identifier-naming-constexpr-function-case), [`ConstexprFunctionPrefix`](#readability-identifier-naming-constexpr-function-prefix),
  [`ConstexprFunctionSuffix`](#readability-identifier-naming-constexpr-function-suffix), [`ConstexprFunctionIgnoredRegexp`](#readability-identifier-naming-constexpr-function-ignored-regexp)
- [`ConstexprMethodCase`](#readability-identifier-naming-constexpr-method-case), [`ConstexprMethodPrefix`](#readability-identifier-naming-constexpr-method-prefix),
  [`ConstexprMethodSuffix`](#readability-identifier-naming-constexpr-method-suffix), [`ConstexprMethodIgnoredRegexp`](#readability-identifier-naming-constexpr-method-ignored-regexp)
- [`ConstexprVariableCase`](#readability-identifier-naming-constexpr-variable-case), [`ConstexprVariablePrefix`](#readability-identifier-naming-constexpr-variable-prefix),
  [`ConstexprVariableSuffix`](#readability-identifier-naming-constexpr-variable-suffix), [`ConstexprVariableIgnoredRegexp`](#readability-identifier-naming-constexpr-variable-ignored-regexp),
  [`ConstexprVariableHungarianPrefix`](#readability-identifier-naming-constexpr-variable-hungarian-prefix)
- [`EnumCase`](#readability-identifier-naming-enum-case), [`EnumPrefix`](#readability-identifier-naming-enum-prefix), [`EnumSuffix`](#readability-identifier-naming-enum-suffix),
  [`EnumIgnoredRegexp`](#readability-identifier-naming-enum-ignored-regexp)
- [`EnumConstantCase`](#readability-identifier-naming-enum-constant-case), [`EnumConstantPrefix`](#readability-identifier-naming-enum-constant-prefix),
  [`EnumConstantSuffix`](#readability-identifier-naming-enum-constant-suffix), [`EnumConstantIgnoredRegexp`](#readability-identifier-naming-enum-constant-ignored-regexp),
  [`EnumConstantHungarianPrefix`](#readability-identifier-naming-enum-constant-hungarian-prefix)
- [`FunctionCase`](#readability-identifier-naming-function-case), [`FunctionPrefix`](#readability-identifier-naming-function-prefix), [`FunctionSuffix`](#readability-identifier-naming-function-suffix),
  [`FunctionIgnoredRegexp`](#readability-identifier-naming-function-ignored-regexp)
- [`GlobalConstexprVariableCase`](#readability-identifier-naming-global-constexpr-variable-case),
  [`GlobalConstexprVariablePrefix`](#readability-identifier-naming-global-constexpr-variable-prefix),
  [`GlobalConstexprVariableSuffix`](#readability-identifier-naming-global-constexpr-variable-suffix),
  [`GlobalConstexprVariableIgnoredRegexp`](#readability-identifier-naming-global-constexpr-variable-ignored-regexp),
  [`GlobalConstexprVariableHungarianPrefix`](#readability-identifier-naming-global-constexpr-variable-hungarian-prefix)
- [`GlobalConstantCase`](#readability-identifier-naming-global-constant-case), [`GlobalConstantPrefix`](#readability-identifier-naming-global-constant-prefix),
  [`GlobalConstantSuffix`](#readability-identifier-naming-global-constant-suffix), [`GlobalConstantIgnoredRegexp`](#readability-identifier-naming-global-constant-ignored-regexp),
  [`GlobalConstantHungarianPrefix`](#readability-identifier-naming-global-constant-hungarian-prefix)
- [`GlobalConstantPointerCase`](#readability-identifier-naming-global-constant-pointer-case),
  [`GlobalConstantPointerPrefix`](#readability-identifier-naming-global-constant-pointer-prefix),
  [`GlobalConstantPointerSuffix`](#readability-identifier-naming-global-constant-pointer-suffix),
  [`GlobalConstantPointerIgnoredRegexp`](#readability-identifier-naming-global-constant-pointer-ignored-regexp),
  [`GlobalConstantPointerHungarianPrefix`](#readability-identifier-naming-global-constant-pointer-hungarian-prefix)
- [`GlobalFunctionCase`](#readability-identifier-naming-global-function-case), [`GlobalFunctionPrefix`](#readability-identifier-naming-global-function-prefix),
  [`GlobalFunctionSuffix`](#readability-identifier-naming-global-function-suffix), [`GlobalFunctionIgnoredRegexp`](#readability-identifier-naming-global-function-ignored-regexp)
- [`GlobalPointerCase`](#readability-identifier-naming-global-pointer-case), [`GlobalPointerPrefix`](#readability-identifier-naming-global-pointer-prefix),
  [`GlobalPointerSuffix`](#readability-identifier-naming-global-pointer-suffix), [`GlobalPointerIgnoredRegexp`](#readability-identifier-naming-global-pointer-ignored-regexp),
  [`GlobalPointerHungarianPrefix`](#readability-identifier-naming-global-pointer-hungarian-prefix)
- [`GlobalVariableCase`](#readability-identifier-naming-global-variable-case), [`GlobalVariablePrefix`](#readability-identifier-naming-global-variable-prefix),
  [`GlobalVariableSuffix`](#readability-identifier-naming-global-variable-suffix), [`GlobalVariableIgnoredRegexp`](#readability-identifier-naming-global-variable-ignored-regexp),
  [`GlobalVariableHungarianPrefix`](#readability-identifier-naming-global-variable-hungarian-prefix)
- [`InlineNamespaceCase`](#readability-identifier-naming-inline-namespace-case), [`InlineNamespacePrefix`](#readability-identifier-naming-inline-namespace-prefix),
  [`InlineNamespaceSuffix`](#readability-identifier-naming-inline-namespace-suffix), [`InlineNamespaceIgnoredRegexp`](#readability-identifier-naming-inline-namespace-ignored-regexp)
- [`LambdaCaptureCase`](#readability-identifier-naming-lambda-capture-case), [`LambdaCapturePrefix`](#readability-identifier-naming-lambda-capture-prefix),
  [`LambdaCaptureSuffix`](#readability-identifier-naming-lambda-capture-suffix), [`LambdaCaptureIgnoredRegexp`](#readability-identifier-naming-lambda-capture-ignored-regexp),
  [`LambdaCaptureHungarianPrefix`](#readability-identifier-naming-lambda-capture-hungarian-prefix)
- [`LocalConstexprVariableCase`](#readability-identifier-naming-local-constexpr-variable-case),
  [`LocalConstexprVariablePrefix`](#readability-identifier-naming-local-constexpr-variable-prefix),
  [`LocalConstexprVariableSuffix`](#readability-identifier-naming-local-constexpr-variable-suffix),
  [`LocalConstexprVariableIgnoredRegexp`](#readability-identifier-naming-local-constexpr-variable-ignored-regexp),
  [`LocalConstexprVariableHungarianPrefix`](#readability-identifier-naming-local-constexpr-variable-hungarian-prefix)
- [`LocalConstantCase`](#readability-identifier-naming-local-constant-case), [`LocalConstantPrefix`](#readability-identifier-naming-local-constant-prefix),
  [`LocalConstantSuffix`](#readability-identifier-naming-local-constant-suffix), [`LocalConstantIgnoredRegexp`](#readability-identifier-naming-local-constant-ignored-regexp),
  [`LocalConstantHungarianPrefix`](#readability-identifier-naming-local-constant-hungarian-prefix)
- [`LocalConstantPointerCase`](#readability-identifier-naming-local-constant-pointer-case),
  [`LocalConstantPointerPrefix`](#readability-identifier-naming-local-constant-pointer-prefix),
  [`LocalConstantPointerSuffix`](#readability-identifier-naming-local-constant-pointer-suffix),
  [`LocalConstantPointerIgnoredRegexp`](#readability-identifier-naming-local-constant-pointer-ignored-regexp),
  [`LocalConstantPointerHungarianPrefix`](#readability-identifier-naming-local-constant-pointer-hungarian-prefix)
- [`LocalPointerCase`](#readability-identifier-naming-local-pointer-case), [`LocalPointerPrefix`](#readability-identifier-naming-local-pointer-prefix),
  [`LocalPointerSuffix`](#readability-identifier-naming-local-pointer-suffix), [`LocalPointerIgnoredRegexp`](#readability-identifier-naming-local-pointer-ignored-regexp),
  [`LocalPointerHungarianPrefix`](#readability-identifier-naming-local-pointer-hungarian-prefix)
- [`LocalVariableCase`](#readability-identifier-naming-local-variable-case), [`LocalVariablePrefix`](#readability-identifier-naming-local-variable-prefix),
  [`LocalVariableSuffix`](#readability-identifier-naming-local-variable-suffix), [`LocalVariableIgnoredRegexp`](#readability-identifier-naming-local-variable-ignored-regexp),
  [`LocalVariableHungarianPrefix`](#readability-identifier-naming-local-variable-hungarian-prefix)
- [`MacroDefinitionCase`](#readability-identifier-naming-macro-definition-case), [`MacroDefinitionPrefix`](#readability-identifier-naming-macro-definition-prefix),
  [`MacroDefinitionSuffix`](#readability-identifier-naming-macro-definition-suffix), [`MacroDefinitionIgnoredRegexp`](#readability-identifier-naming-macro-definition-ignored-regexp)
- [`MemberCase`](#readability-identifier-naming-member-case), [`MemberPrefix`](#readability-identifier-naming-member-prefix), [`MemberSuffix`](#readability-identifier-naming-member-suffix),
  [`MemberIgnoredRegexp`](#readability-identifier-naming-member-ignored-regexp), [`MemberHungarianPrefix`](#readability-identifier-naming-member-hungarian-prefix)
- [`MethodCase`](#readability-identifier-naming-method-case), [`MethodPrefix`](#readability-identifier-naming-method-prefix), [`MethodSuffix`](#readability-identifier-naming-method-suffix),
  [`MethodIgnoredRegexp`](#readability-identifier-naming-method-ignored-regexp)
- [`NamespaceCase`](#readability-identifier-naming-namespace-case), [`NamespacePrefix`](#readability-identifier-naming-namespace-prefix),
  [`NamespaceSuffix`](#readability-identifier-naming-namespace-suffix), [`NamespaceIgnoredRegexp`](#readability-identifier-naming-namespace-ignored-regexp)
- [`ParameterCase`](#readability-identifier-naming-parameter-case), [`ParameterPrefix`](#readability-identifier-naming-parameter-prefix),
  [`ParameterSuffix`](#readability-identifier-naming-parameter-suffix), [`ParameterIgnoredRegexp`](#readability-identifier-naming-parameter-ignored-regexp),
  [`ParameterHungarianPrefix`](#readability-identifier-naming-parameter-hungarian-prefix)
- [`ParameterPackCase`](#readability-identifier-naming-parameter-pack-case), [`ParameterPackPrefix`](#readability-identifier-naming-parameter-pack-prefix),
  [`ParameterPackSuffix`](#readability-identifier-naming-parameter-pack-suffix), [`ParameterPackIgnoredRegexp`](#readability-identifier-naming-parameter-pack-ignored-regexp)
- [`PointerParameterCase`](#readability-identifier-naming-pointer-parameter-case), [`PointerParameterPrefix`](#readability-identifier-naming-pointer-parameter-prefix),
  [`PointerParameterSuffix`](#readability-identifier-naming-pointer-parameter-suffix), [`PointerParameterIgnoredRegexp`](#readability-identifier-naming-pointer-parameter-ignored-regexp),
  [`PointerParameterHungarianPrefix`](#readability-identifier-naming-pointer-parameter-hungarian-prefix)
- [`PrivateMemberCase`](#readability-identifier-naming-private-member-case), [`PrivateMemberPrefix`](#readability-identifier-naming-private-member-prefix),
  [`PrivateMemberSuffix`](#readability-identifier-naming-private-member-suffix), [`PrivateMemberIgnoredRegexp`](#readability-identifier-naming-private-member-ignored-regexp),
  [`PrivateMemberHungarianPrefix`](#readability-identifier-naming-private-member-hungarian-prefix)
- [`PrivateMethodCase`](#readability-identifier-naming-private-method-case), [`PrivateMethodPrefix`](#readability-identifier-naming-private-method-prefix),
  [`PrivateMethodSuffix`](#readability-identifier-naming-private-method-suffix), [`PrivateMethodIgnoredRegexp`](#readability-identifier-naming-private-method-ignored-regexp)
- [`ProtectedMemberCase`](#readability-identifier-naming-protected-member-case), [`ProtectedMemberPrefix`](#readability-identifier-naming-protected-member-prefix),
  [`ProtectedMemberSuffix`](#readability-identifier-naming-protected-member-suffix), [`ProtectedMemberIgnoredRegexp`](#readability-identifier-naming-protected-member-ignored-regexp),
  [`ProtectedMemberHungarianPrefix`](#readability-identifier-naming-protected-member-hungarian-prefix)
- [`ProtectedMethodCase`](#readability-identifier-naming-protected-method-case), [`ProtectedMethodPrefix`](#readability-identifier-naming-protected-method-prefix),
  [`ProtectedMethodSuffix`](#readability-identifier-naming-protected-method-suffix), [`ProtectedMethodIgnoredRegexp`](#readability-identifier-naming-protected-method-ignored-regexp)
- [`PublicMemberCase`](#readability-identifier-naming-public-member-case), [`PublicMemberPrefix`](#readability-identifier-naming-public-member-prefix),
  [`PublicMemberSuffix`](#readability-identifier-naming-public-member-suffix), [`PublicMemberIgnoredRegexp`](#readability-identifier-naming-public-member-ignored-regexp),
  [`PublicMemberHungarianPrefix`](#readability-identifier-naming-public-member-hungarian-prefix)
- [`PublicMethodCase`](#readability-identifier-naming-public-method-case), [`PublicMethodPrefix`](#readability-identifier-naming-public-method-prefix),
  [`PublicMethodSuffix`](#readability-identifier-naming-public-method-suffix), [`PublicMethodIgnoredRegexp`](#readability-identifier-naming-public-method-ignored-regexp)
- [`ScopedEnumConstantCase`](#readability-identifier-naming-scoped-enum-constant-case), [`ScopedEnumConstantPrefix`](#readability-identifier-naming-scoped-enum-constant-prefix),
  [`ScopedEnumConstantSuffix`](#readability-identifier-naming-scoped-enum-constant-suffix),
  [`ScopedEnumConstantIgnoredRegexp`](#readability-identifier-naming-scoped-enum-constant-ignored-regexp)
- [`StaticConstexprVariableCase`](#readability-identifier-naming-static-constexpr-variable-case),
  [`StaticConstexprVariablePrefix`](#readability-identifier-naming-static-constexpr-variable-prefix),
  [`StaticConstexprVariableSuffix`](#readability-identifier-naming-static-constexpr-variable-suffix),
  [`StaticConstexprVariableIgnoredRegexp`](#readability-identifier-naming-static-constexpr-variable-ignored-regexp),
  [`StaticConstexprVariableHungarianPrefix`](#readability-identifier-naming-static-constexpr-variable-hungarian-prefix)
- [`StaticConstantCase`](#readability-identifier-naming-static-constant-case), [`StaticConstantPrefix`](#readability-identifier-naming-static-constant-prefix),
  [`StaticConstantSuffix`](#readability-identifier-naming-static-constant-suffix), [`StaticConstantIgnoredRegexp`](#readability-identifier-naming-static-constant-ignored-regexp),
  [`StaticConstantHungarianPrefix`](#readability-identifier-naming-static-constant-hungarian-prefix)
- [`StaticVariableCase`](#readability-identifier-naming-static-variable-case), [`StaticVariablePrefix`](#readability-identifier-naming-static-variable-prefix),
  [`StaticVariableSuffix`](#readability-identifier-naming-static-variable-suffix), [`StaticVariableIgnoredRegexp`](#readability-identifier-naming-static-variable-ignored-regexp),
  [`StaticVariableHungarianPrefix`](#readability-identifier-naming-static-variable-hungarian-prefix)
- [`StructCase`](#readability-identifier-naming-struct-case), [`StructPrefix`](#readability-identifier-naming-struct-prefix), [`StructSuffix`](#readability-identifier-naming-struct-suffix),
  [`StructIgnoredRegexp`](#readability-identifier-naming-struct-ignored-regexp)
- [`TemplateParameterCase`](#readability-identifier-naming-template-parameter-case), [`TemplateParameterPrefix`](#readability-identifier-naming-template-parameter-prefix),
  [`TemplateParameterSuffix`](#readability-identifier-naming-template-parameter-suffix), [`TemplateParameterIgnoredRegexp`](#readability-identifier-naming-template-parameter-ignored-regexp)
- [`TemplateTemplateParameterCase`](#readability-identifier-naming-template-template-parameter-case),
  [`TemplateTemplateParameterPrefix`](#readability-identifier-naming-template-template-parameter-prefix),
  [`TemplateTemplateParameterSuffix`](#readability-identifier-naming-template-template-parameter-suffix),
  [`TemplateTemplateParameterIgnoredRegexp`](#readability-identifier-naming-template-template-parameter-ignored-regexp)
- [`TypeAliasCase`](#readability-identifier-naming-type-alias-case), [`TypeAliasPrefix`](#readability-identifier-naming-type-alias-prefix),
  [`TypeAliasSuffix`](#readability-identifier-naming-type-alias-suffix), [`TypeAliasIgnoredRegexp`](#readability-identifier-naming-type-alias-ignored-regexp)
- [`TypedefCase`](#readability-identifier-naming-typedef-case), [`TypedefPrefix`](#readability-identifier-naming-typedef-prefix), [`TypedefSuffix`](#readability-identifier-naming-typedef-suffix),
  [`TypedefIgnoredRegexp`](#readability-identifier-naming-typedef-ignored-regexp)
- [`TypeTemplateParameterCase`](#readability-identifier-naming-type-template-parameter-case),
  [`TypeTemplateParameterPrefix`](#readability-identifier-naming-type-template-parameter-prefix),
  [`TypeTemplateParameterSuffix`](#readability-identifier-naming-type-template-parameter-suffix),
  [`TypeTemplateParameterIgnoredRegexp`](#readability-identifier-naming-type-template-parameter-ignored-regexp)
- [`UnionCase`](#readability-identifier-naming-union-case), [`UnionPrefix`](#readability-identifier-naming-union-prefix), [`UnionSuffix`](#readability-identifier-naming-union-suffix),
  [`UnionIgnoredRegexp`](#readability-identifier-naming-union-ignored-regexp)
- [`ValueTemplateParameterCase`](#readability-identifier-naming-value-template-parameter-case),
  [`ValueTemplateParameterPrefix`](#readability-identifier-naming-value-template-parameter-prefix),
  [`ValueTemplateParameterSuffix`](#readability-identifier-naming-value-template-parameter-suffix),
  [`ValueTemplateParameterIgnoredRegexp`](#readability-identifier-naming-value-template-parameter-ignored-regexp)
- [`VariableCase`](#readability-identifier-naming-variable-case), [`VariablePrefix`](#readability-identifier-naming-variable-prefix), [`VariableSuffix`](#readability-identifier-naming-variable-suffix),
  [`VariableIgnoredRegexp`](#readability-identifier-naming-variable-ignored-regexp), [`VariableHungarianPrefix`](#readability-identifier-naming-variable-hungarian-prefix)
- [`VirtualMethodCase`](#readability-identifier-naming-virtual-method-case), [`VirtualMethodPrefix`](#readability-identifier-naming-virtual-method-prefix),
  [`VirtualMethodSuffix`](#readability-identifier-naming-virtual-method-suffix), [`VirtualMethodIgnoredRegexp`](#readability-identifier-naming-virtual-method-ignored-regexp)

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/identifier-naming.html. Licence: Apache-2.0 with LLVM exceptions.
