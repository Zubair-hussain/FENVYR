# OpenMP Support: OpenMP Extensions

The following table provides a quick overview over various OpenMP
extensions and their implementation status. These extensions are not
currently defined by any standard, so links to associated LLVM
documentation are provided. As these extensions mature, they will be
considered for standardization. Please post on the
[Discourse forums (Runtimes - OpenMP category)] to provide feedback.

| Category         | Feature                                                                                                                 | Status             | Reviews                                                        |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------- | ------------------ | -------------------------------------------------------------- |
| atomic extension | ['atomic' strictly nested within 'teams'](https://openmp.llvm.org/docs/openacc/OpenMPExtensions.html#atomicWithinTeams) | `partial`    | [D126323][D126323]                                             |
| device extension | ['ompx_hold' map type modifier](https://openmp.llvm.org/docs/openacc/OpenMPExtensions.html#ompx-hold)                   | `partial`    | [D106509][D106509], [D106510][D106510]                         |
| device extension | ['ompx_bare' clause on 'target teams' construct](https://www.osti.gov/servlets/purl/2205717)                            | `partial`    | [PR66844][PR66844], [PR70612][PR70612]                         |
| device extension | Multi-dim 'num_teams' and 'thread_limit' clause on 'target teams ompx_bare' construct                                   | `partial`    | [PR99732][PR99732], [PR101407][PR101407], [PR102715][PR102715] |

[D50522]: https://reviews.llvm.org/D50522
[D51107]: https://reviews.llvm.org/D51107
[D51233]: https://reviews.llvm.org/D51233
[D51378]: https://reviews.llvm.org/D51378
[D52359]: https://reviews.llvm.org/D52359
[D52625]: https://reviews.llvm.org/D52625
[D52780]: https://reviews.llvm.org/D52780
[D53079]: https://reviews.llvm.org/D53079
[D53380]: https://reviews.llvm.org/D53380
[D53513]: https://reviews.llvm.org/D53513
[D54342]: https://reviews.llvm.org/D54342
[D54441]: https://reviews.llvm.org/D54441
[D55078]: https://reviews.llvm.org/D55078
[D55719]: https://reviews.llvm.org/D55719
[D55892]: https://reviews.llvm.org/D55892
[D55982]: https://reviews.llvm.org/D55982
[D56326]: https://reviews.llvm.org/D56326
[D57576]: https://reviews.llvm.org/D57576
[D58074]: https://reviews.llvm.org/D58074
[D58523]: https://reviews.llvm.org/D58523
[D58638]: https://reviews.llvm.org/D58638
[D59474]: https://reviews.llvm.org/D59474
[D60972]: https://reviews.llvm.org/D60972
[D64095]: https://reviews.llvm.org/D64095
[D67294]: https://reviews.llvm.org/D67294
[D69204]: https://reviews.llvm.org/D69204
[D71179]: https://reviews.llvm.org/D71179
[D71830]: https://reviews.llvm.org/D71830
[D71847]: https://reviews.llvm.org/D71847
[D74144]: https://reviews.llvm.org/D74144
[D74956]: https://reviews.llvm.org/D74956
[D75591]: https://reviews.llvm.org/D75591
[D76342]: https://reviews.llvm.org/D76342
[D83061]: https://reviews.llvm.org/D83061
[D83062]: https://reviews.llvm.org/D83062
[D84422]: https://reviews.llvm.org/D84422
[D84711]: https://reviews.llvm.org/D84711
[D84712]: https://reviews.llvm.org/D84712
[D90752]: https://reviews.llvm.org/D90752
[D91944]: https://reviews.llvm.org/D91944
[D92427]: https://reviews.llvm.org/D92427
[D95003]: https://reviews.llvm.org/D95003
[D97085]: https://reviews.llvm.org/D97085
[D98558]: https://reviews.llvm.org/D98558
[D98815]: https://reviews.llvm.org/D98815
[D98834]: https://reviews.llvm.org/D98834
[D99459]: https://reviews.llvm.org/D99459
[D99537]: https://reviews.llvm.org/D99537
[D99679]: https://reviews.llvm.org/D99679
[D99914]: https://reviews.llvm.org/D99914
[D99995]: https://reviews.llvm.org/D99995
[D100514]: https://reviews.llvm.org/D100514
[D105648]: https://reviews.llvm.org/D105648
[D106509]: https://reviews.llvm.org/D106509
[D106510]: https://reviews.llvm.org/D106510
[D106674]: https://reviews.llvm.org/D106674
[D109635]: https://reviews.llvm.org/D109635
[D113540]: https://reviews.llvm.org/D113540
[D115683]: https://reviews.llvm.org/D115683
[D116261]: https://reviews.llvm.org/D116261
[D116637]: https://reviews.llvm.org/D116637
[D118383]: https://reviews.llvm.org/D118383
[D118547]: https://reviews.llvm.org/D118547
[D118632]: https://reviews.llvm.org/D118632
[D120007]: https://reviews.llvm.org/D120007
[D120200]: https://reviews.llvm.org/D120200
[D120290]: https://reviews.llvm.org/D120290
[D120671]: https://reviews.llvm.org/D120671
[D122107]: https://reviews.llvm.org/D122107
[D123235]: https://reviews.llvm.org/D123235
[D123286]: https://reviews.llvm.org/D123286
[D125828]: https://reviews.llvm.org/D125828
[D125912]: https://reviews.llvm.org/D125912
[D126321]: https://reviews.llvm.org/D126321
[D126323]: https://reviews.llvm.org/D126323
[D127855]: https://reviews.llvm.org/D127855
[D128347]: https://reviews.llvm.org/D128347
[D131830]: https://reviews.llvm.org/D131830
[D136103]: https://reviews.llvm.org/D136103
[D138769]: https://reviews.llvm.org/D138769
[D139166]: https://reviews.llvm.org/D139166
[D141531]: https://reviews.llvm.org/D141531
[D141540]: https://reviews.llvm.org/D141540
[D141545]: https://reviews.llvm.org/D141545
[D144634]: https://reviews.llvm.org/D144634
[D145823]: https://reviews.llvm.org/D145823
[D146418]: https://reviews.llvm.org/D146418
[D152054]: https://reviews.llvm.org/D152054
[D155003]: https://reviews.llvm.org/D155003
[D157933]: https://reviews.llvm.org/D157933
[PR66844]: https://github.com/llvm/llvm-project/pull/66844
[PR70612]: https://github.com/llvm/llvm-project/pull/70612
[PR135807]: https://github.com/llvm/llvm-project/pull/135807
[PR90499]: https://github.com/llvm/llvm-project/pull/90499
[PR92030]: https://github.com/llvm/llvm-project/pull/92030
[PR92916]: https://github.com/llvm/llvm-project/pull/92916
[PR93022]: https://github.com/llvm/llvm-project/pull/93022
[PR97429]: https://github.com/llvm/llvm-project/pull/97429
[PR99732]: https://github.com/llvm/llvm-project/pull/99732
[PR101101]: https://github.com/llvm/llvm-project/pull/101101
[PR101407]: https://github.com/llvm/llvm-project/pull/101407
[PR102715]: https://github.com/llvm/llvm-project/pull/102715
[PR109197]: https://github.com/llvm/llvm-project/pull/109197
[PR114072]: https://github.com/llvm/llvm-project/pull/114072
[PR114883]: https://github.com/llvm/llvm-project/pull/114883
[PR119891]: https://github.com/llvm/llvm-project/pull/119891
[PR121741]: https://github.com/llvm/llvm-project/pull/121741
[PR121746]: https://github.com/llvm/llvm-project/pull/121746
[PR121814]: https://github.com/llvm/llvm-project/pull/121814
[PR121914]: https://github.com/llvm/llvm-project/pull/121914
[PR121916]: https://github.com/llvm/llvm-project/pull/121916
[PR125621]: https://github.com/llvm/llvm-project/pull/125621
[PR125933]: https://github.com/llvm/llvm-project/pull/125933
[PR128640]: https://github.com/llvm/llvm-project/pull/128640
[PR129888]: https://github.com/llvm/llvm-project/pull/129888
[PR129938]: https://github.com/llvm/llvm-project/pull/129938
[PR134709]: https://github.com/llvm/llvm-project/pull/134709
[PR138294]: https://github.com/llvm/llvm-project/pull/138294
[PR139293]: https://github.com/llvm/llvm-project/pull/139293
[PR143442]: https://github.com/llvm/llvm-project/pull/143442
[PR144635]: https://github.com/llvm/llvm-project/pull/144635
[PR146093]: https://github.com/llvm/llvm-project/pull/146093
[PR146403]: https://github.com/llvm/llvm-project/pull/146403
[PR146404]: https://github.com/llvm/llvm-project/pull/146404
[PR146405]: https://github.com/llvm/llvm-project/pull/146405
[PR148048]: https://github.com/llvm/llvm-project/pull/148048
[PR149036]: https://github.com/llvm/llvm-project/pull/149036
[PR149586]: https://github.com/llvm/llvm-project/pull/149586
[PR152786]: https://github.com/llvm/llvm-project/pull/152786
[PR153683]: https://github.com/llvm/llvm-project/pull/153683
[PR153807]: https://github.com/llvm/llvm-project/pull/153807
[PR154779]: https://github.com/llvm/llvm-project/pull/154779
[PR157025]: https://github.com/llvm/llvm-project/pull/157025
[PR158134]: https://github.com/llvm/llvm-project/pull/158134
[PR158336]: https://github.com/llvm/llvm-project/pull/158336
[PR158370]: https://github.com/llvm/llvm-project/pull/158370
[PR158712]: https://github.com/llvm/llvm-project/pull/158712
[PR159112]: https://github.com/llvm/llvm-project/pull/159112
[PR159628]: https://github.com/llvm/llvm-project/pull/159628
[PR160659]: https://github.com/llvm/llvm-project/pull/160659
[PR161213]: https://github.com/llvm/llvm-project/pull/161213
[PR162910]: https://github.com/llvm/llvm-project/pull/162910
[PR168898]: https://github.com/llvm/llvm-project/pull/168898
[PR168905]: https://github.com/llvm/llvm-project/pull/168905
[PR169558]: https://github.com/llvm/llvm-project/pull/169558
[PR169603]: https://github.com/llvm/llvm-project/pull/169603
[PR170578]: https://github.com/llvm/llvm-project/pull/170578
[PR173931]: https://github.com/llvm/llvm-project/pull/173931
[PR174646]: https://github.com/llvm/llvm-project/pull/174646
[PR174659]: https://github.com/llvm/llvm-project/pull/174659
[PR186281]: https://github.com/llvm/llvm-project/pull/186281
[PR189347]: https://github.com/llvm/llvm-project/pull/189347
[PR191114]: https://github.com/llvm/llvm-project/pull/191114
[PR194050]: https://github.com/llvm/llvm-project/pull/194050
[PR194168]: https://github.com/llvm/llvm-project/pull/194168
[PR195829]: https://github.com/llvm/llvm-project/pull/195829
[PR196431]: https://github.com/llvm/llvm-project/pull/196431
[PR206412]: https://github.com/llvm/llvm-project/pull/206412
[PR206977]: https://github.com/llvm/llvm-project/pull/206977
[PR208353]: https://github.com/llvm/llvm-project/pull/208353
[PR210213]: https://github.com/llvm/llvm-project/pull/210213
[PR222745]: https://github.com/llvm/llvm-project/pull/222745
[PR252456]: https://github.com/llvm/llvm-project/pull/252456

[discourse forums (runtimes - openmp category)]: https://discourse.llvm.org/c/runtimes/openmp/35

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
