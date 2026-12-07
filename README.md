## delei

使用bevy crate并参考bevy_render，学习并实现整个渲染流程



## extract

bevy将渲染分离出MainApp，创建一个单独的subapp为RenderApp

在渲染前，RenderApp会提取MainApp的数据，以准备gpu资源，这个过程称之为`extract`

将需要渲染的数据提取后，两个subapp便可以并行运行，bevy称之为**Pipelined Rendering**，MainApp继续下一帧的模拟逻辑，而RenderApp继续当前帧的渲染

### 连接两个世界

主要靠标记SyncToSubWorld这个组件，有了这个组件，bevy_extract里的SyncWorldPlugin将自动连接两个世界的entity

光有连接不够，还需要具体的extract步骤，通过将提取逻辑写在ExtractSchedule里。当每次app update后，会在subapp会调用extract运行ExtractSchedule所有的system，这时数据就从MainApp复制到了RenderApp



## window

要想使用wgpu渲染画面，在这之前得拿到window

bevy_window的WindowPlugin初始创建了`PrimaryWindow`这个组件和携带窗口实际handle的`RawHandleWrapperHolder`

bevy_winit会在窗口实际创建时将handle保存下来
