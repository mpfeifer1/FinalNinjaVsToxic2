package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1653")]
   public dynamic class bangs3_443 extends MovieClip
   {
      
      public function bangs3_443()
      {
         super();
         addFrameScript(45,this.frame46);
      }
      
      internal function frame46() : *
      {
         NitromeGame.sound_manager.playSound("bang" + (1 + (Math.random() * 3 >> 0)));
      }
   }
}

