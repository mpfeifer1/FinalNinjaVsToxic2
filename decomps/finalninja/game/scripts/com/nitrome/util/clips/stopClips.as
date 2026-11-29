package com.nitrome.util.clips
{
   import flash.display.DisplayObjectContainer;
   import flash.display.MovieClip;
   
   public function stopClips(param1:DisplayObjectContainer) : void
   {
      var _loc2_:int = 0;
      while(_loc2_ < param1.numChildren)
      {
         if(param1.getChildAt(_loc2_) is MovieClip)
         {
            (param1.getChildAt(_loc2_) as MovieClip).stop();
         }
         if(param1.getChildAt(_loc2_) is DisplayObjectContainer)
         {
            com.nitrome.util.clips.stopClips(param1.getChildAt(_loc2_) as DisplayObjectContainer);
         }
         _loc2_++;
      }
   }
}

